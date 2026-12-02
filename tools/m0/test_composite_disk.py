"""Tests for tools/m0/composite_disk.py. Standard library only.

Run with:  python -m unittest discover -s tools/m0 -p "test_*.py"
"""

import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import composite_disk as cd  # noqa: E402


def make_gpt(
    backup_lba: int = 63,
    entry_lba: int = 2,
    partitions: list[tuple[str, int, int]] | None = None,
) -> bytes:
    """Build a minimal GPT header image: zero MBR, header, entries."""
    partitions = partitions or [("misc", 40, 41), ("super", 48, 55)]
    entries = bytearray(4 * 128)
    for index, (label, first, last) in enumerate(partitions):
        entry = bytearray(128)
        entry[0:16] = b"\x0f\xc6\x3d\xaf" + b"\x00" * 12
        struct.pack_into("<QQ", entry, 32, first, last)
        entry[56:56 + len(label) * 2] = label.encode("utf-16-le")
        entries[index * 128:(index + 1) * 128] = entry
    image = bytearray(entry_lba * cd.SECTOR + len(entries))
    header = bytearray(92)
    header[0:8] = cd.GPT_SIGNATURE
    struct.pack_into("<I", header, 12, 92)
    struct.pack_into("<Q", header, 24, 1)
    struct.pack_into("<Q", header, 32, backup_lba)
    struct.pack_into("<Q", header, 40, 34)
    struct.pack_into("<Q", header, 48, backup_lba - 1)
    struct.pack_into("<Q", header, 72, entry_lba)
    struct.pack_into("<I", header, 80, 4)
    struct.pack_into("<I", header, 84, 128)
    image[cd.SECTOR:cd.SECTOR + len(header)] = header
    image[entry_lba * cd.SECTOR:entry_lba * cd.SECTOR + len(entries)] = entries
    return bytes(image)


class VarintTests(unittest.TestCase):
    def test_roundtrip(self):
        for value in (0, 1, 127, 128, 300, 2**32, 2**64 - 1):
            encoded = cd.write_varint(value)
            decoded, pos = cd.read_varint(encoded, 0)
            self.assertEqual(decoded, value)
            self.assertEqual(pos, len(encoded))

    def test_truncated(self):
        with self.assertRaises(ValueError):
            cd.read_varint(b"\x80", 0)


class DescriptorTests(unittest.TestCase):
    def test_magic_is_fifteen_bytes(self):
        self.assertEqual(len(cd.MAGIC), 15)
        self.assertTrue(cd.MAGIC.startswith(b"composite_disk"))

    def test_roundtrip(self):
        disk = cd.CompositeDisk(
            version=cd.VERSION,
            length=4096,
            components=[
                cd.Component("/a/header.img", 0),
                cd.Component("/a/super.img", 512, cd.READ_WRITE),
                cd.Component("/a/footer.img", 3584),
            ],
        )
        parsed = cd.parse_descriptor(cd.encode_descriptor(disk))
        self.assertEqual(parsed, disk)

    def test_proto3_defaults_are_omitted(self):
        # A read-only component at offset 0 must encode only its path: crosvm's
        # own writer omits zero-valued fields, and a byte-identical rebuild
        # depends on doing the same.
        component = cd.Component("/x", 0, cd.READ_ONLY, 0)
        self.assertEqual(cd.encode_component(component), b"\x0a\x02/x")

    def test_nonzero_fields_are_emitted(self):
        encoded = cd.encode_component(cd.Component("/x", 512, cd.READ_WRITE))
        self.assertIn(b"\x10\x80\x04", encoded)  # offset 512
        self.assertIn(b"\x18\x01", encoded)      # read-write

    def test_rejects_bad_magic(self):
        with self.assertRaises(ValueError):
            cd.parse_descriptor(b"not a disk")

    def test_rejects_truncated(self):
        with self.assertRaises(ValueError):
            cd.parse_descriptor(cd.MAGIC + b"\x0a")


class GptTests(unittest.TestCase):
    def test_parses_header_not_at_zero(self):
        # Cuttlefish ships an empty sector 0, so the signature is at 512.
        backup, partitions = cd.parse_gpt_header(make_gpt(backup_lba=63))
        self.assertEqual(backup, 63)
        self.assertEqual([p.label for p in partitions], ["misc", "super"])
        self.assertEqual(partitions[0].offset, 40 * 512)
        self.assertEqual(partitions[0].size, 2 * 512)
        self.assertEqual(partitions[1].offset, 48 * 512)

    def test_rejects_image_without_signature(self):
        with self.assertRaises(ValueError):
            cd.parse_gpt_header(b"\x00" * 4096)

    def test_rejects_truncated_entries(self):
        image = make_gpt()
        with self.assertRaises(ValueError):
            cd.parse_gpt_header(image[:1024 + 64])


class BuildTests(unittest.TestCase):
    def test_builds_descriptor_from_gpt_and_images(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "header.img").write_bytes(make_gpt(backup_lba=63))
            (root / "footer.img").write_bytes(b"\x00" * 512)
            (root / "misc.img").write_bytes(b"\x00" * 1024)
            (root / "super.img").write_bytes(b"\x00" * 4096)
            out = root / "disk.img"

            args = cd.argparse.Namespace(
                gpt_header=root / "header.img",
                gpt_footer=root / "footer.img",
                partition=[f"misc={root / 'misc.img'}:rw", f"super={root / 'super.img'}"],
                allow_partial=False,
                out=out,
            )
            self.assertEqual(cd.build(args), 0)
            disk = cd.parse_descriptor(out.read_bytes())
            self.assertEqual(disk.version, 2)
            self.assertEqual(disk.length, 64 * 512)
            self.assertEqual(len(disk.components), 4)
            by_path = {Path(c.path).name: c for c in disk.components}
            self.assertEqual(by_path["misc.img"].read_write, cd.READ_WRITE)
            self.assertEqual(by_path["super.img"].read_write, cd.READ_ONLY)
            self.assertEqual(by_path["footer.img"].offset, 64 * 512 - 512)

    def test_rejects_oversized_partition(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "header.img").write_bytes(make_gpt(backup_lba=63))
            (root / "footer.img").write_bytes(b"\x00" * 512)
            (root / "misc.img").write_bytes(b"\x00" * 2048)  # holds 1024
            (root / "super.img").write_bytes(b"\x00" * 4096)
            args = cd.argparse.Namespace(
                gpt_header=root / "header.img",
                gpt_footer=root / "footer.img",
                partition=[f"misc={root / 'misc.img'}", f"super={root / 'super.img'}"],
                allow_partial=False,
                out=root / "disk.img",
            )
            with self.assertRaises(SystemExit):
                cd.build(args)

    def test_rejects_missing_partition_by_default(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "header.img").write_bytes(make_gpt(backup_lba=63))
            (root / "footer.img").write_bytes(b"\x00" * 512)
            (root / "misc.img").write_bytes(b"\x00" * 1024)
            args = cd.argparse.Namespace(
                gpt_header=root / "header.img",
                gpt_footer=root / "footer.img",
                partition=[f"misc={root / 'misc.img'}"],
                allow_partial=False,
                out=root / "disk.img",
            )
            with self.assertRaises(SystemExit):
                cd.build(args)


if __name__ == "__main__":
    unittest.main()
