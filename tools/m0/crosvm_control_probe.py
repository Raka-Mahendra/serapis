"""Call one crosvm_control symbol through ctypes.

Used by M0 to prove the VMM control path (ADR-0004) without writing Rust FFI
first. The symbol name is always given through --call, because that name has to be
read from the crosvm source, not guessed.
"""

from __future__ import annotations

import argparse
import ctypes
import sys


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--lib", required=True, help="libcrosvm_control.so / .dll")
    parser.add_argument("--socket", required=True, help="the crosvm --socket path")
    parser.add_argument("--call", required=True, help="e.g. crosvm_client_suspend_vm")
    parser.add_argument("--restype", default="bool", choices=["bool", "int"])
    args = parser.parse_args()

    lib = ctypes.CDLL(args.lib)
    function = getattr(lib, args.call, None)
    if function is None:
        print(f"symbol {args.call} is missing in {args.lib}", file=sys.stderr)
        return 2

    function.argtypes = [ctypes.c_char_p]
    function.restype = ctypes.c_bool if args.restype == "bool" else ctypes.c_int

    result = function(args.socket.encode())
    print(f"{args.call}({args.socket}) -> {result}")
    return 0 if result else 1


if __name__ == "__main__":
    raise SystemExit(main())
