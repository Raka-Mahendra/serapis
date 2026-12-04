# M1 acceptance

Date: 2026-12-05
Host: the nested VirtualBox VM with the 2D backend and `Xvfb`, no GPU. ADR-0011 requires a
non-nested KVM host with a GPU for the frame-rate and latency gates, so this host cannot
produce a full pass.

## The acceptance table

| # | Linux x64 | Evidence |
|---|---|---|
| 1 | Install Serapis from the release archive | not run: no release archive or installer yet |
| 2 | `serapis init` | not run: `init` is not implemented |
| 3 | `serapis session start` | not run: `session start` is not implemented and the window is not wired to the VM |
| 4 | `serapis app install <apk>` | pass in isolation: `installed ... (Success)`; `pm list packages` shows the package ([control plane](2026-12-04-m1-control-plane.md)) |
| 5 | `serapis app launch <pkg>` | pass in isolation: `launched com.android.settings` ([control plane](2026-12-04-m1-control-plane.md)) |
| 6 | Play 10 seconds of audio | not run: no working Linux audio backend is proven in-guest |
| 7 | `serapis app shot <pkg> -o shot.png` | pass in isolation: a 709149-byte PNG, 720x1280 ([control plane](2026-12-04-m1-control-plane.md)) |
| 8 | `serapis session stop` | not run: `session stop` is not implemented |
| 9 | Force power-off while the session is live | not run: the recovery path is not implemented |

| Item | Value |
|---|---|
| crosvm commit | `80376d9` |
| image build ID | `16968706` (`CP2A.260605.016`) |
| time until the window opens | not measured |
| fps during `launchApp` | not measured |
| p95 input to frame latency | not measured |

`app install`, `app launch` and `app shot` were proven through the control plane and the
serial console, not through `session start`, because the shell and the session lifecycle do
not exist yet.

## Verdict

M1 is **not accepted**. The guest control plane is proven end to end (handshake, status,
launch, shot, install), but the acceptance rows that need the product shell (`session
start`/`stop`, the window, audio, recovery) are missing, and the rows that need the
frame-rate and latency numbers require the non-nested KVM host with a GPU (ADR-0011).

No decision changed, so the design document version is unchanged.
