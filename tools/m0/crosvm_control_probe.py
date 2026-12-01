"""Memanggil satu simbol crosvm_control lewat ctypes.

Dipakai M0 untuk membuktikan jalur kendali VMM (ADR-0004) tanpa menulis FFI Rust
lebih dulu. Nama simbol selalu diberikan lewat --call, karena nama itulah yang
harus dibaca dari sumber crosvm, bukan ditebak.
"""

from __future__ import annotations

import argparse
import ctypes
import sys


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--lib", required=True, help="libcrosvm_control.so / .dll")
    parser.add_argument("--socket", required=True, help="jalur --socket crosvm")
    parser.add_argument("--call", required=True, help="mis. crosvm_client_suspend_vm")
    parser.add_argument("--restype", default="bool", choices=["bool", "int"])
    args = parser.parse_args()

    lib = ctypes.CDLL(args.lib)
    function = getattr(lib, args.call, None)
    if function is None:
        print(f"simbol {args.call} tidak ada di {args.lib}", file=sys.stderr)
        return 2

    function.argtypes = [ctypes.c_char_p]
    function.restype = ctypes.c_bool if args.restype == "bool" else ctypes.c_int

    result = function(args.socket.encode())
    print(f"{args.call}({args.socket}) -> {result}")
    return 0 if result else 1


if __name__ == "__main__":
    raise SystemExit(main())
