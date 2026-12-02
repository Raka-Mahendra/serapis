import pathlib
import re

WORDS = set(
    """dan yang untuk dengan tidak adalah pada dari akan sudah belum bisa dalam atau juga masih hanya
    lebih dapat harus karena tetapi namun antara terhadap secara sebagai oleh telah saat ketika jika
    maka setiap semua serta bagi para kami kita saya di ke ini itu apa bila agar bahwa tersebut menjadi
    dilakukan digunakan memiliki terdapat merupakan sehingga sedangkan maupun yaitu yakni tanpa melalui
    setelah sebelum selama""".split()
)

FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`\n]*`")


def score(text: str) -> int:
    body = INLINE.sub(" ", FENCE.sub(" ", text))
    return sum(1 for w in re.findall(r"[A-Za-z]+", body.lower()) if w in WORDS)


rows = []
for p in sorted(pathlib.Path(".").rglob("*.md")):
    if ".git" in p.parts:
        continue
    t = p.read_text(encoding="utf-8")
    n = score(t)
    if n >= 5:
        rows.append((n, len(t.splitlines()), str(p).replace("\\", "/"), t.count("\u2014") + t.count("\u2013")))

print(f"{'ID':>5} {'lines':>5} {'dash':>4}  file")
for n, lines, path, dash in rows:
    print(f"{n:5d} {lines:5d} {dash:4d}  {path}")
print(f"\n{len(rows)} files still Indonesian")
print(f"{sum(r[1] for r in rows)} lines total")
