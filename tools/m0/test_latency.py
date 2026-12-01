"""Uji unit untuk tools/m0/latency.py."""

from __future__ import annotations

import contextlib
import io
import tempfile
import unittest
from pathlib import Path

from tools.m0 import latency


class PressTimesTest(unittest.TestCase):
    def test_parses_btn_touch_down_and_pads_nanoseconds(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "events.txt"
            path.write_text(
                "\n".join(
                    [
                        "[   100.5] /dev/input/event2: EV_KEY       BTN_TOUCH            DOWN",
                        "[   100.520000] /dev/input/event2: EV_KEY       BTN_TOUCH            UP",
                        "[   101.004200] /dev/input/event2: EV_SYN       SYN_REPORT           00000000",
                        "[   102.123456789] /dev/input/event2: EV_KEY       BTN_TOUCH            DOWN",
                    ]
                )
                + "\n",
                encoding="utf-8",
            )
            self.assertEqual(
                latency.press_times_ns(path),
                [100_500_000_000, 102_123_456_789],
            )

    def test_handles_crlf_from_adb_shell(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "events.txt"
            path.write_bytes(
                b"[    12.345000] /dev/input/event2: EV_KEY BTN_TOUCH DOWN\r\n"
            )
            self.assertEqual(latency.press_times_ns(path), [12_345_000_000])


class FrameTimesTest(unittest.TestCase):
    def test_extracts_present_column_and_filters_sentinels(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "frames.txt"
            path.write_text(
                "\n".join(
                    [
                        "16666666",
                        "0\t0\t0",
                        "1000000000\t1018000000\t1005000000",
                        "1016666666\t9223372036854775807\t1012000000",
                        "980000000\t995000000\t985000000",
                    ]
                )
                + "\n",
                encoding="utf-8",
            )
            self.assertEqual(
                latency.frame_times_ns(path),
                [995_000_000, 1_018_000_000],
            )


class LatencyStatsTest(unittest.TestCase):
    def test_matches_each_press_to_earliest_following_frame(self) -> None:
        presses = [100_000_000, 200_000_000, 500_000_000]
        frames = [90_000_000, 125_000_000, 240_000_000]
        self.assertEqual(latency.compute_deltas_ms(presses, frames), [25, 40])

    def test_percentile_single_and_multi(self) -> None:
        self.assertEqual(latency.percentile([42], 0.50), 42)
        self.assertEqual(latency.percentile([42], 0.95), 42)
        values = [10, 20, 30, 40, 50]
        self.assertEqual(latency.percentile(values, 0.50), 30)
        self.assertEqual(latency.percentile(values, 0.95), 50)


class CliTest(unittest.TestCase):
    def test_main_prints_summary_for_valid_inputs(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            events = Path(tmp) / "events.txt"
            frames = Path(tmp) / "frames.txt"
            events.write_text(
                "\n".join(
                    [
                        "[   10.000000] /dev/input/event2: EV_KEY BTN_TOUCH DOWN",
                        "[   10.500000] /dev/input/event2: EV_KEY BTN_TOUCH DOWN",
                        "[   11.000000] /dev/input/event2: EV_KEY BTN_TOUCH DOWN",
                    ]
                )
                + "\n",
                encoding="utf-8",
            )
            frames.write_text(
                "\n".join(
                    [
                        "16666666",
                        "10000000000 10020000000 10010000000",
                        "10500000000 10535000000 10515000000",
                        "11000000000 11060000000 11030000000",
                    ]
                )
                + "\n",
                encoding="utf-8",
            )
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                rc = latency.main(["--events", str(events), "--frames", str(frames)])
            self.assertEqual(rc, 0)
            self.assertEqual(stdout.getvalue().strip(), "n=3 p50=35 ms p95=60 ms max=60 ms")

    def test_main_returns_1_when_no_frame_after_tap(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            events = Path(tmp) / "events.txt"
            frames = Path(tmp) / "frames.txt"
            events.write_text(
                "[   20.000000] /dev/input/event2: EV_KEY BTN_TOUCH DOWN\n",
                encoding="utf-8",
            )
            frames.write_text("16666666\n10000000000 10020000000 10010000000\n", encoding="utf-8")
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                rc = latency.main(["--events", str(events), "--frames", str(frames)])
            self.assertEqual(rc, 1)


if __name__ == "__main__":
    unittest.main()
