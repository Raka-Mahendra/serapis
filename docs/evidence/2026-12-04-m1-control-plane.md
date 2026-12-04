# M1 control plane: CLI to supervisor to agent

Date: 2026-12-04
Task: connect the host control plane and drive the Guest Agent from the CLI.

## Result

| Command | Result |
|---|---|
| `serapis status` | `state: ready`, `agent: 0.1.0` |
| `serapis status --json` | `{"boot_state":"ready","agent_version":"0.1.0"}` |
| `serapis app launch com.android.settings` | `launched com.android.settings` |
| `serapis app shot com.android.settings -o shot.png` | `saved /tmp/shot.png (709149 bytes)`; `file` reports PNG 720 x 1280 RGBA |
| `serapis app install /tmp/mini/mini.apk` | `installed /tmp/mini/mini.apk (Success)`; `pm list packages` shows `dev.serapis.mini` |

All three commands work end to end. The CLI writes an `RpcRequest` frame to the
supervisor control socket, the supervisor forwards it on `hvc3`, the agent
answers, and the `RpcResponse` returns to the CLI.

## How the hop is built

| Process | Change |
|---|---|
| Supervisor | binds `<root>/control.sock`; in the run loop it forwards one request frame to `hvc3` and the response back, bounded by 35 s |
| CLI | `--control <path>` selects the socket; `status`, `app launch`, `app shot` build an `RpcRequest` and decode the `RpcResponse` |
| Agent | serves `get_status`, `launch_app`, `get_screenshot`; launch goes through the framework |

The supervisor is a transparent hop: it does not parse `params` or `result`, so a
new method only changes the CLI and the agent.

## What was broken and fixed

| Symptom | Cause | Fix |
|---|---|---|
| agent `appId=10039`, not the system uid | `android:sharedUserId` sat on `<application>`, where PackageManager ignores it | move it to `<manifest>`; the agent then joins `android.uid.system` |
| `app launch` died with exit 137 | `monkey` runs as the app uid and is killed | resolve the launch intent and call `startActivity` in-process |
| `app shot` failed to take the screenshot | `screencap` as the unprivileged app uid cannot capture; root and shell could | the system uid from the manifest fix makes `screencap` succeed |
| `app shot` then failed in the CLI | the CLI parsed the base64 `result` as a second JSON string | decode the `result` base64 directly |

After the fixes, `dumpsys package` shows the agent in `android.uid.system`, and
`screencap` returns a 707082-byte PNG both as root and through the agent.

## Install transfer

`app install` reads the APK on the host and sends it as `install_package`
requests: `begin` (name and size), one `chunk` per 512 KiB of raw bytes encoded
as base64 inside the frame, then `commit`. The supervisor forwards each request
unchanged. On commit the agent closes the cache file, runs `pm install -r` as the
system uid, deletes the file, and returns the `pm` output. A unit test keeps one
full chunk under the 1 MiB frame cap.

## Agent tty fix confirmed

The handshake completed (`handshake complete; the guest reported boot_completed`)
after `makeRaw` was changed to wait for `stty` to finish before returning, while
the shell keeps the descriptor open.

## Next step

The control plane, status, launch, shot and install are all verified. The rest of
M1 is the window and input (Task 10), which needs the non-nested KVM host with a
GPU for the frame-rate and latency gates, then audio/clipboard (Task 11), the
developer bridge (Task 12) and the acceptance run (Task 14).
