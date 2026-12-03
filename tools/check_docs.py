"""The Serapis documentation checker.

Validates:
  * every relative link in Markdown points at a file or directory that exists
  * no link escapes the repository
  * every SVG parses as XML
  * text files use LF, UTF-8, and end with a newline

No external dependencies.

    python -m tools.check_docs
"""

from __future__ import annotations

import re
import sys
import urllib.parse
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# `run/` holds local artifacts (help text, logs, images) that do not enter git; its
# contents follow the tool that produced them and are not subject to the documentation
# rules.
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

# Matches the target in [text](target) as well as ![alt](target).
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
                errors.append(f"{rel(path)}:{lineno} link escapes the repository: {target}")
                continue
            if not resolved.exists():
                errors.append(f"{rel(path)}:{lineno} target does not exist: {target}")
    return errors


def check_svgs() -> list[str]:
    errors: list[str] = []
    for path in iter_files({".svg"}):
        try:
            ET.parse(path)
        except ET.ParseError as exc:
            errors.append(f"{rel(path)} invalid SVG: {exc}")
    return errors


def check_text_encoding() -> list[str]:
    errors: list[str] = []
    for path in iter_files(TEXT_SUFFIXES):
        data = path.read_bytes()
        if b"\r\n" in data:
            errors.append(f"{rel(path)} uses CRLF, expected LF")
        if data and not data.endswith(b"\n"):
            errors.append(f"{rel(path)} does not end with a newline")
        try:
            data.decode("utf-8")
        except UnicodeDecodeError as exc:
            errors.append(f"{rel(path)} is not valid UTF-8: {exc.reason}")
    return errors


def main() -> int:
    markdown = list(iter_files({".md"}))
    errors: list[str] = []
    for path in markdown:
        errors.extend(check_links(path))
    errors.extend(check_svgs())
    errors.extend(check_text_encoding())

    if errors:
        print("Documentation check FAILED:\n")
        for error in errors:
            print(f"  - {error}")
        print(f"\n{len(errors)} problems found.")
        return 1

    print(f"OK: {len(markdown)} Markdown files, all relative links valid.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
