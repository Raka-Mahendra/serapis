"""Compare translated Markdown against its committed original.

A translation may change prose and table headers, but it must not change the
skeleton that carries the evidence: headings, fenced code, inline code tokens,
link targets, inline numbers, and total table rows. Anything that moves there is
reported, so a human can decide whether it is a legitimate wording change or
lost data.
"""

import collections
import re
import subprocess
import sys
from pathlib import Path

FENCE = re.compile(r"^```", re.M)
HEADING = re.compile(r"^(#+)\s", re.M)
INLINE_CODE = re.compile(r"`([^`\n]+)`")
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)")
NUMBER = re.compile(r"\b\d+(?:[.:]\d+)*\b")
TABLE_ROW = re.compile(r"^\|.*\|\s*$", re.M)


def metrics(text: str) -> dict:
    fences = len(FENCE.findall(text))
    headings = HEADING.findall(text)
    return {
        "lines": len(text.splitlines()),
        "words": len(text.split()),
        "fences": fences,
        "code_blocks": fences // 2,
        "headings": len(headings),
        "heading_depth": collections.Counter(len(h) for h in headings),
        "table_rows": len(TABLE_ROW.findall(text)),
        "inline_code": collections.Counter(INLINE_CODE.findall(text)),
        "links": collections.Counter(LINK.findall(text)),
        "numbers": collections.Counter(NUMBER.findall(text)),
    }


def git_show(path: str) -> str | None:
    try:
        return subprocess.run(
            ["git", "show", f"HEAD:{path}"],
            capture_output=True, check=True, text=True, encoding="utf-8",
        ).stdout
    except subprocess.CalledProcessError:
        return None


def changed_files() -> list[str]:
    out = subprocess.run(
        ["git", "diff", "--name-only", "HEAD"],
        capture_output=True, check=True, text=True, encoding="utf-8",
    ).stdout
    return [p for p in out.splitlines() if p.endswith(".md")]


def describe(label: str, old, new) -> str | None:
    if isinstance(old, collections.Counter):
        missing = old - new
        added = new - old
        if not missing and not added:
            return None
        parts = []
        if missing:
            parts.append("missing=" + ", ".join(f"{k!r}x{v}" for k, v in list(missing.items())[:6]))
        if added:
            parts.append("added=" + ", ".join(f"{k!r}x{v}" for k, v in list(added.items())[:6]))
        return f"{label}: " + "; ".join(parts)
    if old != new:
        return f"{label}: {old} -> {new}"
    return None


def main() -> int:
    failed = False
    for path in changed_files():
        old = git_show(path)
        if old is None:
            continue
        target = Path(path)
        # A deleted file is not a translation change.
        if not target.is_file():
            continue
        new = target.read_text(encoding="utf-8")
        if old == new:
            continue
        a, b = metrics(old), metrics(new)
        issues = []
        for key in ("fences", "code_blocks", "headings", "heading_depth", "table_rows"):
            issues.append(describe(key, a[key], b[key]))
        for key in ("inline_code", "links", "numbers"):
            issues.append(describe(key, a[key], b[key]))
        issues = [i for i in issues if i]
        if issues:
            failed = True
            print(f"\n{path}")
            for issue in issues:
                print(f"  {issue}")
    if not failed:
        print("OK: every translated file keeps the same structure, code, links, numbers and table rows.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
