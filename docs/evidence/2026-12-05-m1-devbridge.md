# M1 developer bridge

Date: 2026-12-05
Task: Task 12.

## What is in

`crates/serapis-supervisor/src/devbridge.rs`:

| Item | Meaning |
|---|---|
| `DevBridge::new(port, backoff, max_attempts)` | one `adb` endpoint |
| `endpoint()` | `127.0.0.1:<port>`, the guest loopback port ADR-0003 names |
| `backoff()` | `backoff * max(attempts, 1)`, so the first retry is not instant |
| `on_connect()` | resets the attempt counter |
| `on_disconnect()` | `Reconnect { attempt }` up to `max_attempts`, then `GiveUp` |
| `AdbRunner` | the `adb connect` command, kept behind a trait so tests need no `adb` |

Tests: `tests/devbridge.rs` (4) and the unit tests in `devbridge.rs` (2).

| Test | Asserts |
|---|---|
| a dropped connection is reconnected at most three times | `Reconnect` 1, 2, 3, then `GiveUp` |
| a successful connection resets the counter | `on_connect` returns the next attempt to 1 |
| the endpoint is the guest loopback port | `127.0.0.1:6520` |
| the backoff grows with the attempts | 100 ms, 100 ms, 200 ms |
| connect runs adb with the endpoint | a fake runner sees the endpoint |
| a failed connect is reported with the endpoint | the error names the endpoint |

## Deferred

Step 5, a real `adb` session, waits for two things that do not exist yet:

1. the CLI `session start` (the CLI executes only status, launch, shot and install),
2. the guest network loopback path from M0 Task 4.

ADR-0003 keeps `adb` on that path. vsock is not used, and the M0 finding that `adb` over
vsock never connected still stands.
