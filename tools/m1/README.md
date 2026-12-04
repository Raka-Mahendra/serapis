# M1 tools: put the guest agent into the Android images

These tools change the AOSP images the supervisor boots, without `lpunpack`, `lpmake` or an
in-guest install. They were written and used on 2026-12-04/05; the evidence is
[the handshake](../../docs/evidence/2026-12-04-m1-agent-install-handshake.md) and
[the control plane](../../docs/evidence/2026-12-04-m1-control-plane.md). For the remaining M1
work, see [the handoff](../../docs/plans/2026-12-05-m1-handoff.md).

## `lp_tool.py`

Reads the Android super (LP) metadata and extracts a logical partition. `lpunpack` is not
packaged, so this parses the geometry and the primary metadata directly. The pinned image has
two geometry copies before the metadata, so the metadata base is `0x3000`.

    python3 tools/m1/lp_tool.py super.raw --list
    python3 tools/m1/lp_tool.py super.raw --extract system_a --out system_a.img

## `inject_initrd.py`

Adds a file to the initramfs (`--add NAME=PATH`) and/or a line to its bootconfig
(`--bootconfig-add LINE`). It rebuilds the cpio, re-gzips it, and re-appends the bootconfig
with the padding and checksum recomputed for the new length.

    python3 tools/m1/inject_initrd.py \
        --initramfs initramfs.img \
        --add "serapis-agent.apk=serapis-agent-platform.apk" \
        --bootconfig-add androidboot.selinux=permissive \
        --out initramfs-agent.img

## Build and sign the agent

The agent is the Gradle project in `guest/agent`. Build the debug APK, then sign it with the
AOSP test platform key, so PackageManager gives it the `android.uid.system` uid (the manifest
also declares `android:sharedUserId="android.uid.system"`).

    cd guest/agent
    gradle -q assembleDebug
    apk=build/outputs/apk/debug/serapis-agent-debug.apk

    curl -fsSL -o platform.pk8 \
        https://raw.githubusercontent.com/aosp-mirror/platform_build/master/target/product/security/platform.pk8
    curl -fsSL -o platform.x509.pem \
        https://raw.githubusercontent.com/aosp-mirror/platform_build/master/target/product/security/platform.x509.pem
    apksigner sign --key platform.pk8 --cert platform.x509.pem \
        --out serapis-agent-platform.apk "$apk"

The pipeline below expects that signed file.

## The system image pipeline

Run as root on the Linux host. Allow several GiB for the extracted tree.

| Step | Command |
|---|---|
| Extract the partition | `python3 tools/m1/lp_tool.py super.raw --extract system_a --out system_a.img` |
| Copy the tree with labels | `mount -o loop,ro system_a.img /mnt/orig` then `cp -a /mnt/orig/. system_root/` |
| Add the agent | `cp <signed.apk> system_root/system/priv-app/SerapisAgent/serapis-agent.apk` |
| Add the device rule | `system_root/system/etc/init/serapis-hvc.rc` chmods `/dev/hvc3` and `/dev/hvc4` to 0666 |
| Rebuild with labels | `mkfs.erofs -b 4096 -zlz4hc,9 --file-contexts=system_root/system/etc/selinux/plat_file_contexts system_new.img system_root` |
| Recompute verity | `avbtool add_hashtree_footer --image system_verity.img --partition_name system --partition_size 955084800 --hash_algorithm sha256 --salt <salt> --block_size 4096 --do_not_generate_fec` |
| Re-sign `vbmeta_system` | `avbtool make_vbmeta_image --output vbmeta_system.img --algorithm SHA256_RSA4096 --key testkey_rsa4096.pem --rollback_index <n> --flags 0 --include_descriptors_from_image system_ext_a.img --include_descriptors_from_image system_verity.img --include_descriptors_from_image product_a.img` |
| Pad the vbmeta | `truncate -s 65536 vbmeta_system.img` (the composite maps the whole file, so a short file makes reads fail) |
| Write the super | `dd if=system_verity.img of=super.raw bs=4096 seek=71680 conv=notrunc` |

Get `<salt>`, `<n>` (the rollback index) and the partition sizes from the original
`vbmeta_system.img` with `avbtool info_image`. The AVB key is the AOSP test key
(`external/avb/test/data/testkey_rsa4096.pem`), the same key `framework-res.apk` uses.

## Notes that cost time

| Finding | Rule |
|---|---|
| `fsck.erofs --extract` drops `security.selinux` | copy the tree with `cp -a` from a loop mount |
| `mkfs.erofs` must run as root | the tree keeps its owners only then |
| `android:sharedUserId` on `<application>` is ignored | it belongs on `<manifest>` |
| `make_vbmeta_image` writes a short file | pad it to 65536 bytes before the composite |
| the transfer console port is not a free port | the guest reserves `hvc16`; the agent uses `hvc3`/`hvc4` |
| a virtio-console port is a tty | the agent holds its fds open in raw mode (`stty raw`) |
