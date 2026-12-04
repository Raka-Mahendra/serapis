# M1 control plane: CLI to supervisor to agent

Date: 2026-12-04
Task: connect the host control plane and drive the Guest Agent from the CLI.

## Result

| Command | Result |
|---|---|
| `serapis status` | `state: ready`, `agent: 0.1.0` |
| `serapis status --json` | `{"boot_state":"ready","agent_version":"0.1.0"}` |
| `serapis app launch com.android.settings` | `launched com.android.settings` |
| `serapis app shot com.android.settings -o shot.png` | `saved /tmp/shot.png (707082 bytes)`; `file` reports PNG 720 x 1280 RGBA |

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

## Agent tty fix confirmed

The handshake completed (`handshake complete; the guest reported boot_completed`)
after `makeRaw` was changed to wait for `stty` to finish before returning, while
the shell keeps the descriptor open.

## Next step

`app install` is still absent: the agent does not handle `install_package`, and the
APK transfer needs a plan because `hvc3` frames cap at 1 MB (chunk the file or use
the shared directory).
