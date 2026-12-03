# M1: supervisor boots Android to boot_completed

| Item | Value |
|---|---|
| date | 2026-12-03 |
| OS / version | Ubuntu, Linux 6.8.0-151-generic x86_64, inside VirtualBox 7.2.22r175245 |
| CPU / RAM / GPU | Intel Core i5-8350U, 4 vCPU / 3.8 GiB, no GPU passthrough |
| driver version | `n/a`; the guest uses the 2D backend against Xvfb |
| crosvm commit | `80376d9` |
| image build ID | `serapis-m0 image build --vendor ~/cf --out ~/serapis/run/m0-serdir` plus the M0 composite disks in `/tmp/serapis-t8-direct` |

## 1. Layout

| Piece | Value |
|---|---|
| blocks | `overlay.img` (OS composite qcow2) and `persistent_composite.img` |
| consoles | twenty virtio-console ports; `hvc0` is `console=true` |
| RPC and events | `hvc3` two-way Unix socket, `hvc4` one-way Unix socket |
| sensors | `hvc18`/`hvc19` FIFOs driven by `tools/m0/sensors_host.py` |
| GPU | `--gpu displays=[[mode=windowed[720,1280]]],backend=2d --x-display :99 --disable-sandbox` |
| other | `--vsock cid=3 --no-usb --no-smt`, raw serial with `earlycon=true` |

Xvfb runs as `Xvfb :99 -screen 0 1280x1024x24 +extension GLX +render -noreset`.

## 2. Command

```bash
serapis-supervisor \
    --crosvm ~/src/crosvm/target/release/crosvm \
    --root ~/serapis/run/m1-2d \
    --kernel ~/serapis/run/m0-serdir/kernel.bin \
    --initrd ~/serapis/run/m0-serdir/initramfs.img \
    --block /tmp/serapis-t8-direct/overlay.img \
    --block /tmp/serapis-t8-direct/persistent_composite.img \
    --vsock-cid 3 --no-usb --no-smt --mem 2048 \
    --gpu-argument 'displays=[[mode=windowed[720,1280]]],backend=2d' \
    --x-display :99 --disable-sandbox --sensors \
    --handshake-timeout 30 --handshake-attempts 20 --boot-timeout 900
```

## 3. Output

The handshake still fails because the agent is not installed:

```text
serapis-supervisor: no handshake reply after 20 attempts
```

Android itself boots. From `run/m1-2d/hvc0.log`:

```text
[   71.227432] init: ... started service 'bootanim' has pid 861
[  355.503219] init: Command 'mkdir /sys/kernel/tracing/instances/wifi 711' action=sys.boot_completed=1 ...
[  356.692441] init: processing action (sys.boot_completed=1) from (/vendor/etc/init/init.cutf_cvm.rc:93)
```

`sys.boot_completed=1` appears four times; the first is at **355.5 s**.

## 4. What it proves and what it does not

| Claim | Status |
|---|---|
| the supervisor reproduces the M0 working boot layout | proven |
| Android reaches `sys.boot_completed=1` through the supervisor | proven, 355.5 s |
| the 2D backend and the sensors responder are required | consistent with the M0 evidence; both were present here |
| the guest agent answers the handshake | not yet; the APK is signed but not installed |
| the supervisor's doze and restart decisions run against this guest | not yet |

## 5. History

| Date | Change |
|---|---|
| 2026-12-03 | First full boot through the supervisor. `sys.boot_completed=1` at 355.5 s; the handshake still times out without the agent |
