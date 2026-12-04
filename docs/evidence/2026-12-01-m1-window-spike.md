# M1 window ownership spike

Date: 2026-12-05
Task: Task 10, the shell window.

Status: the spike is **not run**. It needs the non-nested KVM host with a GPU
(ADR-0011). This file holds what exists and what the spike still has to measure,
so ADR-0007 can be decided from numbers rather than guesses.

## What exists

| Item | State |
|---|---|
| `crates/serapis-shell` | builds on `eframe` 0.32 ([ADR-0006](../adr/0006-shell-egui.md)) |
| window | `src/main.rs` opens a 420x720 window; `window::App` paints the surface area |
| pointer mapping | `window::map_pointer(pos, rect, screen)` returns a guest pixel, or `None` outside the surface |
| tests | 5 unit tests: center, top-left, last interior pixel, four outside points, an offset surface |

The crate touches no platform-specific window API, so it respects ADR-0007's rule
while that ADR is still Proposed.

## What the spike still has to measure

Run on the non-nested KVM host with a GPU:

| Question | Why it decides ADR-0007 |
|---|---|
| p95 latency added by A (reparent) versus C (texture) | the target is <= 8 ms above the direct path |
| whether the window attaches on resize and multi-monitor | a broken attach rules A out |
| whether keyboard and IME reach the guest without losing an event | A is used only if it loses no keyboard event |
| how much platform-specific code each path needs | the portability reason behind ADR-0006 |

Selection rule from ADR-0007: **A if it attaches without losing keyboard events**,
otherwise C.

ADR-0007 stays **Proposed** until those numbers are here.

## Why not on this host

The M1 measurement host must be non-nested with a GPU (ADR-0011). This host is a
nested VM with the 2D backend and `Xvfb`, so it can build and open the window but
cannot produce a valid latency, fps or keyboard-loss number.
