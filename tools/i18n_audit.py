"""Find files that still contain a significant amount of Indonesian prose.

Every file that a contributor reads is English: Markdown, Rust comments and error
strings, workflow step names, tool output, and configuration comments. This scan
covers them all.

The word list below is Indonesian on purpose, so this file is skipped by its own
scan: it is language data, not prose.

    python tools/i18n_audit.py
"""

import pathlib
import re
import sys

WORDS = set(
    """dan yang untuk dengan tidak adalah pada dari akan sudah belum bisa dalam atau juga masih hanya
    lebih dapat harus karena tetapi namun antara terhadap secara sebagai oleh telah saat ketika jika
    maka setiap semua serta bagi para kami kita saya di ke ini itu apa bila agar bahwa tersebut menjadi
    dilakukan digunakan memiliki terdapat merupakan sehingga sedangkan maupun yaitu yakni tanpa melalui
    setelah sebelum selama periksa pasang uji tes jalur berkas kendali soket peluncuran""".split()
)

SUFFIXES = {
    ".md", ".rs", ".toml", ".yml", ".yaml", ".json", ".py", ".sh", ".txt",
    ".kt", ".kts", ".xml", ".properties",
}
DOTFILES = {".editorconfig", ".gitattributes", ".gitignore"}
SKIP_DIRS = {".git", "target", "run", "node_modules", ".venv"}
SKIP_FILES = {"tools/i18n_audit.py"}

FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`\n]*`")


def score(text: str) -> int:
    body = INLINE.sub(" ", FENCE.sub(" ", text))
    return sum(1 for w in re.findall(r"[A-Za-z]+", body.lower()) if w in WORDS)


def wanted(path: pathlib.Path) -> bool:
    return path.suffix in SUFFIXES or path.name in DOTFILES


rows = []
for p in sorted(pathlib.Path(".").rglob("*")):
    if not p.is_file():
        continue
    parts = p.parts
    if any(part in SKIP_DIRS for part in parts):
        continue
    key = p.as_posix()
    if key in SKIP_FILES:
        continue
    if not wanted(p):
        continue

    t = p.read_text(encoding="utf-8")
    n = score(t)
    if n >= 5:
        rows.append((n, len(t.splitlines()), p.as_posix()))

print(f"{'ID':>5} {'lines':>5}  file")
for n, lines, path in rows:
    print(f"{n:5d} {lines:5d}  {path}")
print(f"\n{len(rows)} files still Indonesian")

sys.exit(1 if rows else 0)
