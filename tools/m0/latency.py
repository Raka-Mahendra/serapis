"""Compute the input-to-frame latency from two Android outputs.

getevent -lt prints the kernel timestamp in seconds since boot.
SurfaceFlinger --latency prints present timestamps in nanoseconds since boot.
Both use the same monotonic clock, so the difference is meaningful.

Limit: guest side only. The host latency (window, OS compositor) is not included.
"""

from __future__ import annotations

import argparse
from bisect import bisect_left
from collections.abc import Sequence
import re
from pathlib import Path

# [   12345.678901] /dev/input/event2: EV_KEY  BTN_TOUCH  DOWN
EVENT_RE = re.compile(r"^\[\s*(\d+)\.(\d+)\].*EV_KEY\s+BTN_TOUCH\s+DOWN\b")
# The latency line: three numbers; the second column is the present time.
FRAME_RE = re.compile(r"^\s*(\d+)\s+(\d+)\s+(\d+)\s*$")
# The Android SurfaceFlinger sentinel for a frame that has not been presented.
INT64_MAX = (1 << 63) - 1


def press_times_ns(path: Path) -> list[int]:
    stamps: list[int] = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = EVENT_RE.match(line)
        if match:
            seconds, fraction = match.groups()
            stamps.append(int(seconds) * 10**9 + int(fraction.ljust(9, "0")[:9]))
    return stamps


def frame_times_ns(path: Path) -> list[int]:
    stamps: list[int] = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = FRAME_RE.match(line)
        if match:
            present = int(match.group(2))
            if 0 < present < INT64_MAX:
                stamps.append(present)
    return sorted(stamps)


def compute_deltas_ms(presses_ns: Sequence[int], frames_ns: Sequence[int]) -> list[int]:
    deltas: list[int] = []
    for press in presses_ns:
        idx = bisect_left(frames_ns, press)
        if idx < len(frames_ns):
            deltas.append((frames_ns[idx] - press) // 10**6)
    return deltas


def percentile(values: Sequence[int], fraction: float) -> int:
    index = min(len(values) - 1, int(round(fraction * (len(values) - 1))))
    return values[index]


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--events", type=Path, required=True)
    parser.add_argument("--frames", type=Path, required=True)
    args = parser.parse_args(argv)

    presses = press_times_ns(args.events)
    frames = frame_times_ns(args.frames)
    if not presses or not frames:
        print("no data: at least one tap and one frame are required")
        return 1

    deltas = compute_deltas_ms(presses, frames)
    if not deltas:
        print("no frame after the tap: make sure the tap happens while the screen is on")
        return 1

    deltas.sort()
    print(
        f"n={len(deltas)} p50={percentile(deltas, 0.50)} ms "
        f"p95={percentile(deltas, 0.95)} ms max={deltas[-1]} ms"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
