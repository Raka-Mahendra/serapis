# 0007 - Guest window ownership in M1

- **Date:** 2026-12-01
- **Status:** **Proposed**, decided in M1 Task 10, with measurement results
- **Related:** [ADR-0006](0006-shell-egui.md)

## Context

The design document states "one host window containing the guest surface", but does not
state who owns that window. The difference is not a detail: it determines how many times
a frame is copied, how IME works, and whether the same code can run on X11, Wayland, and
Windows.

What is available today:

| Path | Mechanism | Cost |
|---|---|---|
| A. Reparenting | crosvm creates its own window; the Shell calls `SetParent` (Win32) or `XReparentWindow` (X11) | zero copies; fragile on focus, z-order, and IME |
| B. Wayland | crosvm becomes a Wayland client; the Shell becomes a minimal compositor (`smithay`) | zero copies; the Shell must become a compositor |
| C. Texture | crosvm renders to a shared buffer; the Shell uploads it as an `egui` texture | one copy per frame; most portable |

Path B depends on the crosvm display backend available for the `gfxstream` feature. That
is **not verified** and must be checked from `crosvm run --help` before it is considered
seriously.

## Decision to be taken

Decided in M1 Task 10 after a 3 day spike on paths A and C, with evidence:

1. additional p95 latency (target: less than or equal to 8 ms above the direct path),
2. whether the window attaches correctly on resize and multi-monitor,
3. whether keyboard and IME reach the guest without losing events,
4. the amount of platform-specific code required.

Selection rule: **A is used if it attaches without losing keyboard events**; if not, C.
B is considered only if the crosvm Wayland backend is proven to exist and A fails.

## Consequences until the decision is made

- `serapis-shell` must not import platform-specific window APIs before this ADR has
  status Accepted.
- The frame path in design document §3.3 still applies; what is undecided is only the
  present endpoint, not the render path.
- If the result is C, the M0 latency number (guest side) is no longer the full picture
  and must add the measured copy cost.
