# M1 control plane: CLI to supervisor to agent

Date: 2026-12-04
Task: connect the host control plane and drive the Guest Agent from the CLI.

## Result

| Command | Result |
|---|---|
| `serapis status` | `state: ready`, `agent: 0.1.0` |
| `serapis status --json` | `{"boot_state":"ready","agent_version":"0.1.0"}` |
| `serapis app launch com.android.settings` | `launched com.android.settings` |
| `serapis app shot com.android.settings -o shot.png` | guest error: `screencap ... Failed to take take screenshot. Capturing failed.` |

The transport is verified end to end. The CLI writes an `RpcRequest` frame to the
supervisor control socket, the supervisor forwards it on `hvc3`, the agent
answers, and the `RpcResponse` returns to the CLI. `status` proves it. `launch`
and `shot` reach the agent and return the agent's own error, which is a
guest-side capability problem, not a control-plane problem.

`app shot` produced no file because the guest refused the capture.

## How the hop is built

| Process | Change |
|---|---|
| Supervisor | binds `<root>/control.sock`; in the run loop it forwards one request frame to `hvc3` and the response back, bounded by 35 s |
| CLI | `--control <path>` selects the socket; `status`, `app launch`, `app shot` build an `RpcRequest` and decode the `RpcResponse` |
| Agent | unchanged for the envelope; still serves `get_status`, `launch_app`, `get_screenshot` |

The supervisor is a transparent hop: it does not parse `params` or `result`, so a
new method only changes the CLI and the agent.

## Diagnosis of the guest-side failure

`dumpsys package dev.serapis.agent` on the booted guest:

| Field | Value |
|---|---|
| appId | 10039, not the shared system uid 1000 |
| flags | `SYSTEM DEBUGGABLE HAS_CODE PERSISTENT` |
| privateFlags | `PRIVILEGED` |
| `MANAGE_ACTIVITY_TASKS` | granted `true` |
| `READ_FRAME_BUFFER` | granted `true` |
| signer | `c8a2e9bc...`, the same certificate as `framework-res.apk` |

So the APK is platform-signed and privileged, and both signature permissions are
granted, but PackageManager keeps it at `appId=10039` instead of the
`android.uid.system` shared uid. The SELinux domain is `platform_app`.

Launch does not need that uid. `Shell.launch` now resolves the package's launch
intent and calls `startActivity` in-process, which runs as the agent itself; the
old `monkey` path ran as the app uid and was killed with exit 137.

The shot is still blocked. `screencap` as root produces a 703431-byte PNG, so the
2D backend captures fine. The same command as the app uid fails, so the problem
is the app's ability to call the capture, not the display backend.

## Agent tty fix confirmed

The same run's handshake completed (`handshake complete; the guest reported
boot_completed`) after `makeRaw` was changed to wait for `stty` to finish before
returning, while the shell keeps the descriptor open. Without the wait the boot
event could overtake raw mode and the token frame was cooked again.

## Next step

1. Give the agent an in-process capture path: reflection onto
   `SurfaceControl`/`ScreenCapture` shares the caller's `READ_FRAME_BUFFER` check.
   If that still fails, find why the granted permission is not effective for the
   app uid (the shared-uid rejection and the capture denial may share a cause).
2. `app install` still needs `install_package` in the agent and an APK transfer;
   `hvc3` frames cap at 1 MB, so chunk the file or use the shared directory.
