"""Read and build crosvm "composite disk" descriptors.

A composite disk is not a disk image. It is a small file holding the magic
``composite_disk\\x1d`` followed by a protobuf ``CompositeDisk`` message, and
crosvm assembles a virtual GPT disk from the components it names:

    message ComponentDisk {
      string file_path = 1;
      uint64 offset = 2;                  // guest-visible byte offset
      ReadWriteCapability read_write_capability = 3;
      uint64 file_offset = 4;
    }
    message CompositeDisk {
      uint64 version = 1;                 // 2
      repeated ComponentDisk component_disks = 2;
      uint64 length = 3;                  // total virtual size
    }

This module parses the GPT header image that AOSP ships, so the offsets and the
total length are taken from the partition table itself instead of being guessed.
Only the Python standard library is used.

Usage:
    python tools/m0/composite_disk.py dump     DISK
    python tools/m0/composite_disk.py build    --gpt-header H --gpt-footer F \
        --partition boot=path/boot.img:ro ... --out disk.img
"""

from __future__ import annotations

import argparse
import dataclasses
import struct
import sys
from pathlib import Path

MAGIC = b"composite_disk\x1d"
VERSION = 2
SECTOR = 512
GPT_SIGNATURE = b"EFI PART"
READ_ONLY = 0
READ_WRITE = 1


# ---------------------------------------------------------------- protobuf

def read_varint(buf: bytes, pos: int) -> tuple[int, int]:
    value = 0
    shift = 0
    while True:
        if pos >= len(buf):
            raise ValueError("truncated varint")
        byte = buf[pos]
        pos += 1
        value |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return value, pos
        shift += 7
        if shift > 63:
            raise ValueError("varint too long")


def write_varint(value: int) -> bytes:
    if value < 0:
        raise ValueError("varint must be non-negative")
    out = bytearray()
    while True:
        byte = value & 0x7F
        value >>= 7
        if value:
            out.append(byte | 0x80)
        else:
            out.append(byte)
            return bytes(out)


def tag(field: int, wire: int) -> bytes:
    return write_varint((field << 3) | wire)


def field_bytes(field: int, value: bytes) -> bytes:
    return tag(field, 2) + write_varint(len(value)) + value


def field_string(field: int, value: str) -> bytes:
    return field_bytes(field, value.encode())


def field_varint(field: int, value: int) -> bytes:
    return tag(field, 0) + write_varint(value)


@dataclasses.dataclass
class Component:
    path: str
    offset: int
    read_write: int = READ_ONLY
    file_offset: int = 0


@dataclasses.dataclass
class CompositeDisk:
    version: int
    length: int
    components: list[Component]


def parse_descriptor(data: bytes) -> CompositeDisk:
    if not data.startswith(MAGIC):
        raise ValueError("not a composite disk descriptor (bad magic)")
    pos = len(MAGIC)
    version = 0
    length = 0
    components: list[Component] = []
    while pos < len(data):
        key, pos = read_varint(data, pos)
        field, wire = key >> 3, key & 7
        if wire != 2 and wire != 0:
            raise ValueError(f"unsupported wire type {wire} for field {field}")
        if wire == 0:
            value, pos = read_varint(data, pos)
            if field == 1:
                version = value
            elif field == 3:
                length = value
            continue
        size, pos = read_varint(data, pos)
        payload = data[pos:pos + size]
        pos += size
        if field == 2:
            components.append(parse_component(payload))
    return CompositeDisk(version, length, components)


def parse_component(payload: bytes) -> Component:
    path = ""
    offset = 0
    read_write = READ_ONLY
    file_offset = 0
    pos = 0
    while pos < len(payload):
        key, pos = read_varint(payload, pos)
        field, wire = key >> 3, key & 7
        if wire == 0:
            value, pos = read_varint(payload, pos)
            if field == 2:
                offset = value
            elif field == 3:
                read_write = value
            elif field == 4:
                file_offset = value
        elif wire == 2:
            size, pos = read_varint(payload, pos)
            if field == 1:
                path = payload[pos:pos + size].decode()
            pos += size
        else:
            raise ValueError(f"unsupported wire type {wire}")
    return Component(path, offset, read_write, file_offset)


def encode_component(component: Component) -> bytes:
    out = field_string(1, component.path)
    if component.offset:
        out += field_varint(2, component.offset)
    if component.read_write != READ_ONLY:
        out += field_varint(3, component.read_write)
    if component.file_offset:
        out += field_varint(4, component.file_offset)
    return out


def encode_descriptor(disk: CompositeDisk) -> bytes:
    out = bytearray(MAGIC)
    out += field_varint(1, disk.version)
    for component in disk.components:
        out += field_bytes(2, encode_component(component))
    out += field_varint(3, disk.length)
    return bytes(out)


# --------------------------------------------------------------------- GPT

@dataclasses.dataclass
class Partition:
    label: str
    first_lba: int
    last_lba: int

    @property
    def offset(self) -> int:
        return self.first_lba * SECTOR

    @property
    def size(self) -> int:
        return (self.last_lba - self.first_lba + 1) * SECTOR


def parse_gpt_header(data: bytes) -> tuple[int, int]:
    """Return (backup_lba, partitions) from a GPT header sector image.

    Cuttlefish ships the header image with an empty sector 0 (it builds the
    protective MBR itself), so the signature sits at 512 rather than 0.
    """
    index = data.find(GPT_SIGNATURE, 0, 4096)
    if index < 0 or index % SECTOR:
        raise ValueError("no GPT header signature found in the first 4 KiB")
    base = index - SECTOR  # byte offset of LBA 0 in this image
    header = data[index:]
    backup_lba = struct.unpack_from("<Q", header, 32)[0]
    entry_lba = struct.unpack_from("<Q", header, 72)[0]
    count = struct.unpack_from("<I", header, 80)[0]
    entry_size = struct.unpack_from("<I", header, 84)[0]
    if entry_size < 128:
        raise ValueError(f"unexpected GPT entry size {entry_size}")
    entries_at = base + entry_lba * SECTOR
    entries = data[entries_at:entries_at + count * entry_size]
    if len(entries) < count * entry_size:
        raise ValueError("GPT partition entries are truncated")

    partitions: list[Partition] = []
    for index in range(count):
        raw = entries[index * entry_size:(index + 1) * entry_size]
        if not raw or raw[0:16] == b"\x00" * 16:
            continue
        first_lba, last_lba = struct.unpack_from("<QQ", raw, 32)
        label = raw[56:128].decode("utf-16-le").rstrip("\x00")
        partitions.append(Partition(label, first_lba, last_lba))
    return backup_lba, partitions


# -------------------------------------------------------------------- CLI

def dump(path: Path) -> int:
    disk = parse_descriptor(path.read_bytes())
    print(f"{path}")
    print(f"  version {disk.version}, length {disk.length} bytes ({disk.length / SECTOR:.0f} sectors)")
    print(f"  {'offset':>14}  {'bytes':>14}  rw  path")
    previous_end = 0
    for component in sorted(disk.components, key=lambda c: c.offset):
        size = Path(component.path).stat().st_size if Path(component.path).exists() else 0
        gap = "" if component.offset == previous_end else f"  gap {component.offset - previous_end}"
        print(f"  {component.offset:14d}  {size:14d}  {component.read_write}   {component.path}{gap}")
        previous_end = max(previous_end, component.offset + size)
    if previous_end != disk.length:
        print(f"  note: components end at {previous_end}, descriptor length is {disk.length}")
    return 0


def show_gpt(path: Path) -> int:
    backup_lba, partitions = parse_gpt_header(path.read_bytes())
    print(f"{path}: backup_lba {backup_lba}, {backup_lba + 1} sectors ({backup_lba + 1} * 512 bytes)")
    print(f"  {'label':22} {'first':>10} {'last':>10} {'offset':>12} {'size':>12}")
    for part in partitions:
        print(
            f"  {part.label:22} {part.first_lba:10d} {part.last_lba:10d} "
            f"{part.offset:12d} {part.size:12d}"
        )
    return 0


def build(args: argparse.Namespace) -> int:
    header = args.gpt_header.read_bytes()
    footer = args.gpt_footer.read_bytes()
    backup_lba, partitions = parse_gpt_header(header)
    length = (backup_lba + 1) * SECTOR
    by_label = {p.label: p for p in partitions}

    components = [
        Component(str(args.gpt_header.resolve()), 0, READ_ONLY),
    ]
    seen: set[str] = set()
    for spec in args.partition:
        label, rest = spec.split("=", 1)
        writable = False
        if rest.endswith(":rw"):
            rest, writable = rest[:-3], True
        elif rest.endswith(":ro"):
            rest = rest[:-3]
        if label not in by_label:
            raise SystemExit(f"partition {label!r} is not in the GPT header")
        if label in seen:
            raise SystemExit(f"partition {label!r} is listed twice")
        seen.add(label)
        part = by_label[label]
        path = Path(rest)
        size = path.stat().st_size
        if size > part.size:
            raise SystemExit(
                f"{path} is {size} bytes, partition {label} holds {part.size}"
            )
        components.append(
            Component(str(path.resolve()), part.offset, READ_WRITE if writable else READ_ONLY)
        )

    missing = set(by_label) - seen
    if missing and not args.allow_partial:
        raise SystemExit(
            "no image for GPT partition(s): " + ", ".join(sorted(missing))
            + " (pass --allow-partial to build a sparse disk)"
        )

    components.append(Component(str(args.gpt_footer.resolve()), length - len(footer), READ_ONLY))

    disk = CompositeDisk(VERSION, length, components)
    args.out.write_bytes(encode_descriptor(disk))
    print(
        f"wrote {args.out} ({len(encode_descriptor(disk))} bytes): "
        f"{len(components)} components, {length} bytes virtual"
    )
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    dump_parser = sub.add_parser("dump", help="print a descriptor")
    dump_parser.add_argument("disk", type=Path)

    gpt_parser = sub.add_parser("gpt", help="print the partitions in a GPT header image")
    gpt_parser.add_argument("header", type=Path)

    build_parser = sub.add_parser("build", help="build a descriptor from a GPT and images")
    build_parser.add_argument("--gpt-header", type=Path, required=True)
    build_parser.add_argument("--gpt-footer", type=Path, required=True)
    build_parser.add_argument("--partition", action="append", default=[], metavar="LABEL=PATH[:ro|:rw]")
    build_parser.add_argument("--allow-partial", action="store_true")
    build_parser.add_argument("--out", type=Path, required=True)
    build_parser.set_defaults(func=build)

    args = parser.parse_args()
    if args.command == "dump":
        return dump(args.disk)
    if args.command == "gpt":
        return show_gpt(args.header)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
