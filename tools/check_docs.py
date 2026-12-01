"""Pemeriksa dokumentasi Serapis.

Memvalidasi:
  * setiap tautan relatif di Markdown menunjuk ke berkas atau direktori yang ada
  * tautan tidak keluar dari repositori
  * setiap SVG dapat di-parse sebagai XML
  * berkas teks memakai LF, UTF-8, dan diakhiri baris baru

Tanpa dependensi eksternal.

    python -m tools.check_docs
"""

from __future__ import annotations

import re
import sys
import urllib.parse
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# `run/` berisi artefak lokal (help, log, image) yang tidak masuk git; isinya
# mengikuti alat yang menghasilkannya dan tidak tunduk pada aturan dokumentasi.
IGNORED_DIRS = {
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    "out",
    ".venv",
    "run",
}
TEXT_SUFFIXES = {".md", ".yml", ".yaml", ".py", ".toml", ".txt", ".json", ".rs"}
SKIP_PREFIXES = ("http://", "https://", "mailto:", "tel:")

# Menangkap target pada [teks](target) maupun ![alt](target).
LINK_RE = re.compile(r"!?\[[^\]]*\]\(\s*([^)\s]+)")


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def iter_files(suffixes: set[str]):
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file():
            continue
        if any(part in IGNORED_DIRS for part in path.relative_to(ROOT).parts):
            continue
        if path.suffix.lower() in suffixes:
            yield path


def check_links(path: Path) -> list[str]:
    errors: list[str] = []
    text = path.read_text(encoding="utf-8")
    for lineno, line in enumerate(text.splitlines(), start=1):
        for target in LINK_RE.findall(line):
            if target.startswith(SKIP_PREFIXES) or target.startswith("#"):
                continue
            relative = urllib.parse.unquote(target.split("#", 1)[0])
            if not relative:
                continue
            resolved = (path.parent / relative).resolve()
            try:
                resolved.relative_to(ROOT)
            except ValueError:
                errors.append(f"{rel(path)}:{lineno} tautan keluar repositori: {target}")
                continue
            if not resolved.exists():
                errors.append(f"{rel(path)}:{lineno} target tidak ada: {target}")
    return errors


def check_svgs() -> list[str]:
    errors: list[str] = []
    for path in iter_files({".svg"}):
        try:
            ET.parse(path)
        except ET.ParseError as exc:
            errors.append(f"{rel(path)} SVG tidak valid: {exc}")
    return errors


def check_text_encoding() -> list[str]:
    errors: list[str] = []
    for path in iter_files(TEXT_SUFFIXES):
        data = path.read_bytes()
        if b"\r\n" in data:
            errors.append(f"{rel(path)} memakai CRLF, seharusnya LF")
        if data and not data.endswith(b"\n"):
            errors.append(f"{rel(path)} tidak diakhiri baris baru")
        try:
            data.decode("utf-8")
        except UnicodeDecodeError as exc:
            errors.append(f"{rel(path)} bukan UTF-8 valid: {exc.reason}")
    return errors


def main() -> int:
    markdown = list(iter_files({".md"}))
    errors: list[str] = []
    for path in markdown:
        errors.extend(check_links(path))
    errors.extend(check_svgs())
    errors.extend(check_text_encoding())

    if errors:
        print("Pemeriksaan dokumentasi GAGAL:\n")
        for error in errors:
            print(f"  - {error}")
        print(f"\n{len(errors)} masalah ditemukan.")
        return 1

    print(f"OK — {len(markdown)} berkas Markdown, seluruh tautan relatif valid.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
