# M1 agent install and handshake attempt

Date: 2026-12-04
Task: install the signed guest agent into the M0 Android image and verify the
supervisor handshake end to end.

## Summary

The signed agent is injected into the Android system image offline, scanned as a
system app, and started. The supervisor boots Android to `sys.boot_completed=1`
and reaches the handshake. The handshake itself is not yet complete: the
virtio-console port used for the token is a tty and corrupts the framed bytes.

## What is proven

| Item | Evidence |
|---|---|
| Offline injection works | `system_a` EROFS is extracted, the agent is added at `/system/priv-app/SerapisAgent/serapis-agent.apk`, and the image is rebuilt and written into `super.raw` |
| SELinux labels are preserved | `mkfs.erofs --file-contexts plat_file_contexts` gives `init` the `init_exec` label and files the `system_file` label |
| AVB verity is recomputed | `avbtool add_hashtree_footer` plus a re-signed `vbmeta_system` with the AOSP test AVB key (public key sha1 `2597c218aae470a130f61162feaae70afd97f011`) |
| The agent is a system app | `pm list packages` shows `package:dev.serapis.agent`, and `/system/priv-app/SerapisAgent` lists the APK |
| The agent process runs | `ps` shows `u0_a39 dev.serapis.agent` |
| The agent opens `hvc3` | `avc` denials for `comm="v.serapis.agent" name="hvc3"` with `permissive=1`, and `comm="stty"` doing a termios ioctl on `/dev/hvc3` |
| Permissive SELinux and device perms | `getenforce` is `Permissive`; an init rule sets `/dev/hvc3` and `/dev/hvc4` to `0666` |
| The supervisor boots the guest | `sys.boot_completed=1` appears; the supervisor records `handshake complete` only when the handshake returns |

## How the image is built

| Step | Tool | Note |
|---|---|---|
| Read the LP metadata | `run/lp_tool.py` | `lpunpack` is not packaged; the parser reads the geometry and the primary metadata |
| Copy the tree with labels | `mount` then `cp -a` | `fsck.erofs --extract` drops `security.selinux`, so the tree is copied from a loop mount instead |
| Relabel and rebuild | `mkfs.erofs --file-contexts` | Labels come from `/system/etc/selinux/plat_file_contexts` |
| Recompute verity | `avbtool add_hashtree_footer` | FEC is skipped; the `fec` helper is not installed |
| Re-sign | `avbtool make_vbmeta_image --flags 0` | Rebuilt from the partition descriptors and the AOSP test key |
| Write back | `dd` into `super.raw` | Fills the `system_a` extent at sector 573440 |

The `initramfs` is also extended to add `androidboot.selinux=permissive` for
these bring-up runs (`run/inject_initrd.py --bootconfig-add`).

## The remaining problem

The handshake fails with `invalid frame: length ... exceeds the 1048576 limit`.
The token leaves the host as a well-formed frame, but the bytes the supervisor
reads on `hvc3` do not start with that frame header.

The channel is a virtio-console port, which is a tty. A tty procures input in
canonical mode by default and echoes what it receives. Two orderings were tried:

| Order | Result |
|---|---|
| Handshake first, boot event second | the token is buffered before the agent opens `hvc3` and is then transformed by the tty |
| Boot event first, handshake second | the token is sent only after the agent is up, but the framing is still wrong |

The agent now sets `hvc3` and `hvc4` to raw mode with `stty` before reading
(`AgentService.makeRaw`), and the session waits for `boot_completed` before the
handshake (`session::boot`). Both are committed. Neither is sufficient, so the
tty is not the whole story, or the raw setting does not survive the separate
`open` calls the agent makes for its input and output streams.

## Recommended next step

Make the agent's channels a byte stream rather than a cooked tty. Options:

1. Have the agent keep one `FileDescriptor` per channel open, set termios on it
   with an ioctl, and do all reads and writes on that same descriptor.
2. Have the agent hold the port open in raw mode for the process lifetime so the
   setting cannot be lost between `open` calls.
3. Send the handshake before the framework starts, from an init service, so the
   order does not depend on Android boot timing.

The next run should capture the first bytes the supervisor reads on `hvc3`, so
the transformation the tty applies is visible instead of inferred.
