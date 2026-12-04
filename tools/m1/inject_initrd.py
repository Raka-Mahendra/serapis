#!/usr/bin/env python3
"""Add a file to the Serapis initramfs and rewrite the bootconfig tail.

The initramfs Serapis boots is a gzip cpio followed by a `bootconfig` section:

    [gzip cpio][bootconfig text][padding][size le32][checksum le32]["#BOOTCONFIG\\n"]

`crates/serapis-hypervisor/src/image.rs` builds it, and the kernel reads the
bootconfig from that tail. This script decodes the cpio, appends one member,
re-gzips it, and re-appends the same bootconfig text with the padding and
checksum recomputed for the new length.
"""

import argparse
import gzip
import struct
import sys

TRAILER = b"#BOOTCONFIG\n"
FOOTER = 8 + len(TRAILER)
NEWC_MAGIC = b"070701"


def align4(value):
    return (value + 3) & ~3


def split_bootconfig(data):
    """Return (initrd, text) after checking the bootconfig magic."""
    if not data.endswith(TRAILER):
        raise SystemExit("input does not end with the bootconfig trailer")
    size = struct.unpack_from("<I", data, len(data) - FOOTER)[0]
    section_start = len(data) - FOOTER - size
    if section_start < 0:
        raise SystemExit("bootconfig size runs past the start of the file")
    section = data[section_start:len(data) - FOOTER]
    text = section.rstrip(b"\x00")
    return data[:section_start], text


def append_bootconfig(initrd, text):
    section = bytearray(text)
    section.append(0)
    while (len(initrd) + len(section) + FOOTER) % 4 != 0:
        section.append(0)
    checksum = sum(section) & 0xFFFFFFFF
    return (
        bytes(initrd)
        + bytes(section)
        + struct.pack("<II", len(section), checksum)
        + TRAILER
    )


def parse_cpio(blob):
    members = []
    pos = 0
    while True:
        if blob[pos:pos + 6] != NEWC_MAGIC:
            raise SystemExit(f"no newc magic at {pos}: {blob[pos:pos + 6]!r}")
        fields = [
            int(blob[pos + 6 + 8 * i:pos + 14 + 8 * i], 16) for i in range(13)
        ]
        (ino, mode, uid, gid, nlink, mtime, filesize,
         devmajor, devminor, rdevmajor, rdevminor, namesize, _check) = fields
        name_start = pos + 110
        name = blob[name_start:name_start + namesize - 1]
        data_start = align4(name_start + namesize)
        body = blob[data_start:data_start + filesize]
        end = align4(data_start + filesize)
        members.append(
            (name, mode, uid, gid, nlink, mtime, devmajor, devminor,
             rdevmajor, rdevminor, body)
        )
        pos = end
        if name == b"TRAILER!!!":
            return members


def emit_member(name, mode, uid, gid, nlink, mtime, devmajor, devminor,
                rdevmajor, rdevminor, body, ino):
    name_bytes = name + b"\x00"
    header = NEWC_MAGIC + b"".join(
        f"{value:08x}".encode() for value in (
            ino, mode, uid, gid, nlink, mtime, len(body), devmajor, devminor,
            rdevmajor, rdevminor, len(name_bytes), 0,
        )
    )
    out = bytearray(header)
    out += name_bytes
    while len(out) % 4 != 0:
        out += b"\x00"
    out += body
    while len(out) % 4 != 0:
        out += b"\x00"
    return bytes(out)


def build_cpio(entries):
    out = bytearray()
    ino = 300000
    for entry in entries:
        if entry[0] == b"TRAILER!!!":
            continue
        name, mode, uid, gid, nlink, mtime, devmajor, devminor, rdevmajor, rdevminor, body = entry
        out += emit_member(name, mode, uid, gid, nlink, mtime, devmajor,
                           devminor, rdevmajor, rdevminor, body, ino)
        ino += 1
    trailer = (b"TRAILER!!!", 0, 0, 0, 1, 0, 0, 0, 0, 0, b"")
    out += emit_member(*trailer, ino)
    return bytes(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--initramfs", required=True)
    ap.add_argument("--add", action="append", default=[], metavar="NAME=PATH")
    ap.add_argument("--bootconfig-add", action="append", default=[],
                    metavar="LINE", help="append a line to the bootconfig text")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    raw = open(args.initramfs, "rb").read()
    initrd, text = split_bootconfig(raw)
    for line in args.bootconfig_add:
        text = text.rstrip(b"\n") + b"\n" + line.encode() + b"\n"
        print(f"bootconfig += {line}")
    print(f"bootconfig text {len(text)} bytes, compressed cpio {len(initrd)} bytes")

    decoded = gzip.decompress(initrd)
    print(f"decoded cpio {len(decoded)} bytes")

    entries = parse_cpio(decoded)
    names = {entry[0] for entry in entries}
    print(f"{len(entries)} members; first {entries[0][0]!r}, last {entries[-1][0]!r}")

    for spec in args.add:
        name, path = spec.split("=", 1)
        key = name.encode()
        body = open(path, "rb").read()
        entries = [entry for entry in entries if entry[0] != key]
        trailer = entries.pop()
        entries.append(
            (key, 0o100644, 0, 0, 1, 0, 0, 0, 0, 0, body)
        )
        entries.append(trailer)
        names.add(key)
        print(f"added {name} ({len(body)} bytes)")

    cpio = build_cpio(entries)
    print(f"rebuilt cpio {len(cpio)} bytes")

    compressed = gzip.compress(cpio, compresslevel=1, mtime=0)
    out = append_bootconfig(compressed, text)
    open(args.out, "wb").write(out)
    print(f"wrote {args.out}: {len(out)} bytes "
          f"(initramfs {len(raw)} -> {len(out)})")


if __name__ == "__main__":
    sys.exit(main())
