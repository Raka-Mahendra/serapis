#!/usr/bin/env python3
"""Minimal Android super (LP) metadata reader and partition extractor.

Reads the geometry and primary metadata, then lists or extracts a logical
partition. Written for the M1 agent injection, where lpunpack is not available.
"""

import argparse
import struct
import sys

GEOMETRY_MAGIC = 0x616C4467
HEADER_MAGIC = 0x414C5030
RESERVED = 4096
GEOMETRY_SIZE = 4096
SECTOR = 512
TARGET_LINEAR = 0


def read_at(f, offset, size):
    f.seek(offset)
    data = f.read(size)
    if len(data) != size:
        raise SystemExit(f"short read at {offset}: {len(data)} != {size}")
    return data


def parse_geometry(f):
    g = read_at(f, RESERVED, GEOMETRY_SIZE)
    magic, struct_size = struct.unpack_from("<II", g, 0)
    if magic != GEOMETRY_MAGIC:
        raise SystemExit(f"bad geometry magic {magic:#x}")
    metadata_max_size, metadata_slot_count, logical_block_size = struct.unpack_from(
        "<III", g, 40
    )
    return {
        "struct_size": struct_size,
        "metadata_max_size": metadata_max_size,
        "metadata_slot_count": metadata_slot_count,
        "logical_block_size": logical_block_size,
    }


def metadata_offset(geometry, slot=0):
    # Layout: reserved, primary geometry, backup geometry, then metadata slots.
    return RESERVED + GEOMETRY_SIZE * 2 + geometry["metadata_max_size"] * slot


def parse_metadata(f, geometry, slot=0):
    base = metadata_offset(geometry, slot)
    header = read_at(f, base, 256)
    magic, major, minor, header_size = struct.unpack_from("<IHHI", header, 0)
    if magic != HEADER_MAGIC:
        raise SystemExit(f"bad header magic at {base:#x}: {magic:#x}")
    tables_size = struct.unpack_from("<I", header, 44)[0]

    def table(off):
        o, n, es = struct.unpack_from("<III", header, off)
        return {"offset": o, "num_entries": n, "entry_size": es}

    return {
        "base": base,
        "major": major,
        "minor": minor,
        "header_size": header_size,
        "tables_size": tables_size,
        "partitions": table(80),
        "extents": table(92),
        "groups": table(104),
        "block_devices": table(116),
        "tables_base": base + header_size,
    }


def read_partitions(f, meta):
    t = meta["partitions"]
    out = []
    for i in range(t["num_entries"]):
        raw = read_at(
            f, meta["tables_base"] + t["offset"] + i * t["entry_size"], t["entry_size"]
        )
        name = raw[:36].split(b"\0", 1)[0].decode("ascii", "replace")
        attributes, first_extent_index, num_extents, group_index = struct.unpack_from(
            "<IIII", raw, 36
        )
        out.append(
            {
                "name": name,
                "attributes": attributes,
                "first_extent_index": first_extent_index,
                "num_extents": num_extents,
                "group_index": group_index,
            }
        )
    return out


def read_extents(f, meta):
    t = meta["extents"]
    out = []
    for i in range(t["num_entries"]):
        raw = read_at(
            f, meta["tables_base"] + t["offset"] + i * t["entry_size"], t["entry_size"]
        )
        num_sectors, target_type, target_data, target_source = struct.unpack_from(
            "<QIQI", raw, 0
        )
        out.append(
            {
                "num_sectors": num_sectors,
                "target_type": target_type,
                "target_data": target_data,
                "target_source": target_source,
            }
        )
    return out


def partition_size(part, extents):
    total = 0
    for e in extents[
        part["first_extent_index"] : part["first_extent_index"] + part["num_extents"]
    ]:
        total += e["num_sectors"] * SECTOR
    return total


def detect_fs(path):
    with open(path, "rb") as f:
        head = f.read(4096)
    if len(head) >= 1024 + 4 and struct.unpack_from("<I", head, 1024)[0] == 0xE0F5E1E2:
        return "erofs"
    if len(head) >= 1082 and struct.unpack_from("<H", head, 1080)[0] == 0xEF53:
        return "ext4"
    return "unknown"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--extract", metavar="NAME")
    ap.add_argument("--out")
    args = ap.parse_args()

    with open(args.image, "rb") as f:
        geometry = parse_geometry(f)
        print("geometry:", geometry)
        meta = parse_metadata(f, geometry)
        print(
            f"metadata base 0x{meta['base']:x} v{meta['major']}.{meta['minor']} "
            f"header_size {meta['header_size']} tables_size {meta['tables_size']}"
        )
        parts = read_partitions(f, meta)
        extents = read_extents(f, meta)
        print(f"{len(parts)} partitions, {len(extents)} extents")

        if args.list:
            for p in parts:
                size = partition_size(p, extents)
                if p["num_extents"] == 0:
                    print(
                        f"{p['name']:<24} {size:>12} attr={p['attributes']:#x} extents=0"
                    )
                    continue
                first = extents[p["first_extent_index"]]
                print(
                    f"{p['name']:<24} {size:>12} attr={p['attributes']:#x} "
                    f"extents={p['num_extents']} "
                    f"first=(type={first['target_type']}, sector={first['target_data']}, "
                    f"sectors={first['num_sectors']})"
                )

        if args.extract:
            part = next((x for x in parts if x["name"] == args.extract), None)
            if not part:
                raise SystemExit(f"no partition {args.extract}")
            out = args.out or args.extract + ".img"
            total = 0
            with open(out, "wb") as o:
                for e in extents[
                    part["first_extent_index"] : part["first_extent_index"]
                    + part["num_extents"]
                ]:
                    if e["target_type"] != TARGET_LINEAR:
                        raise SystemExit(f"extent type {e['target_type']} not linear")
                    f.seek(e["target_data"] * SECTOR)
                    remaining = e["num_sectors"] * SECTOR
                    while remaining:
                        chunk = f.read(min(1 << 20, remaining))
                        if not chunk:
                            raise SystemExit("short read during extract")
                        o.write(chunk)
                        remaining -= len(chunk)
                        total += len(chunk)
            print(f"extracted {args.extract} -> {out} ({total} bytes) fs={detect_fs(out)}")


if __name__ == "__main__":
    sys.exit(main())
