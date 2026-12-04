# M1 agent install and handshake

Date: 2026-12-04
Task: install the signed guest agent into the M0 Android image and verify the
supervisor handshake end to end.

## Summary

The signed agent is injected into the Android system image offline, scanned as a
system app, and started. The supervisor boots Android, completes the handshake,
and receives the agent's `boot_completed` event.

## Result

Latest run, after the watchdog fix:

```
== wait for the handshake
HANDSHAKE OK t=10s
== supervisor result
handshake=1 alive=yes
handshake complete; the guest reported boot_completed
```

`handshake complete` is printed by `run` only after `boot` returns, that is,
after the token was echoed on `hvc3` and the `boot_completed` event arrived on
`hvc4`. `alive=yes` means the supervisor stayed in `Ready` and kept running
instead of restarting. The handshake is verified end to end against the signed
agent.

## What is proven

| Item | Evidence |
|---|---|
| Offline injection works | `system_a` EROFS is extracted, the agent is added at `/system/priv-app/SerapisAgent/serapis-agent.apk`, and the image is rebuilt into `super.raw` |
| SELinux labels are preserved | `mkfs.erofs --file-contexts plat_file_contexts` gives `init` the `init_exec` label and files the `system_file` label |
| AVB verity is recomputed | `avbtool add_hashtree_footer` plus a re-signed `vbmeta_system` with the AOSP test AVB key (public key sha1 `2597c218aae470a130f61162feaae70afd97f011`) |
| The agent is a system app | `pm list packages` shows `package:dev.serapis.agent`; `/system/priv-app/SerapisAgent` lists the APK |
| The agent process runs | `ps` shows `u0_a39 dev.serapis.agent` |
| The agent uses the ports | `avc` records `serapis-hvc3` and `serapis-hvc4` reading and writing `/dev/hvc3` and `/dev/hvc4`, and `stty` setting them |
| Permissive SELinux and device perms | `getenforce` is `Permissive`; an init rule sets `/dev/hvc3` and `/dev/hvc4` to `0666` |
| The handshake completes | `handshake complete; the guest reported boot_completed` |

## How the image is built

| Step | Tool | Note |
|---|---|---|
| Read the LP metadata | `run/lp_tool.py` | `lpunpack` is not packaged; the parser reads the geometry and the primary metadata |
| Copy the tree with labels | `mount` then `cp -a` | `fsck.erofs --extract` drops `security.selinux`, so the tree is copied from a loop mount instead |
| Relabel and rebuild | `mkfs.erofs --file-contexts` | Labels come from `/system/etc/selinux/plat_file_contexts` |
| Recompute verity | `avbtool add_hashtree_footer` | FEC is skipped; the `fec` helper is not installed |
| Re-sign | `avbtool make_vbmeta_image --flags 0` | Rebuilt from the partition descriptors and the AOSP test key |
| Write back | `dd` into `super.raw` | Fills the `system_a` extent at sector 573440 |

The `initramfs` is also extended to add `androidboot.selinux=permissive` and an
init rule sets the two `hvc` device nodes to `0666` for these bring-up runs
(`run/inject_initrd.py --bootconfig-add`).

## The tty problem and its fix

The handshake first failed with `invalid frame: length ... exceeds the 1048576
limit`. The `hvc` ports are ttys, and a tty cooks input (canonical mode,
interrupt characters) and echoes it until raw mode is set. Three changes were
needed:

| Change | Reason |
|---|---|
| The session waits for the agent's `boot_completed` before the handshake | a token written before the agent opens the port is buffered and then cooked |
| The agent sets both `hvc` ports to raw mode | the frame bytes contain `0x03` and `0x00`, which canonical mode treats as control characters |
| The agent keeps the raw fd open for the process lifetime | closing the fd that set raw mode lets the tty fall back to its default, so the later read is cooked again |

The last point was the missing piece. The agent now runs
`exec < /dev/hvcN; stty raw -echo -icanon; exec sleep ...` and leaves that shell
holding the descriptor.

## Watchdog fix

The first verified run ended with `outcome: Restart` shortly after the handshake.
The cause was not the heartbeats: `Driver::on_boot_completed` did not restart the
watchdog clock, which was armed at spawn. A boot longer than
`heartbeat_interval * misses_before_restart` (3 s) made the first tick after the
handshake see the whole boot as silence and restart. The driver now re-arms the
clock when the boot event arrives, guarded by `boot_time_does_not_count_as_silence`
and `the_watchdog_still_restarts_after_a_long_boot`. The live run above reports
`alive=yes`, so the supervisor stayed in `Ready` and kept running. The heartbeat
path is therefore exercised live as well; the 2-hour stability gate is still
open.
