# Linux host for M0

Tasks 1-8 of M0 run only on Linux: building crosvm, running Cuttlefish, and measuring
gfxstream on KVM. This file describes the host that is needed, how to check it, and how to
move the work there.

This file is not a milestone plan. The plan stays in
[2026-12-01-m0-feasibility.md](2026-12-01-m0-feasibility.md); this document only answers
"what should the machine look like".

## 1. Minimum requirements

| Requirement | Check | If it fails |
|---|---|---|
| x86_64 | `uname -m` | M0 and v1 do not support other architectures |
| `/dev/kvm` readable and writable | `test -r /dev/kvm && test -w /dev/kvm && echo ok` | enable VT-x/AMD-V; if this is a VM, enable nested virtualization |
| RAM ≥ 16 GB | `free -g` | lower the guest `--mem` to 2048 and record it as a limitation |
| Free disk ≥ 60 GB | `df -h .` | move `run/` to another disk |
| `git`, `curl`, `python3` | `--version` for each | install from the distro packages |
| `adb` | `adb version` | the `adb` package (Debian/Ubuntu) or `android-tools` (Fedora/Arch) |
| A desktop with a GPU for Task 8 | an active graphical session | a host without a GPU can still do Tasks 2-7 but does not prove gfxstream |

The last row follows from the others rather than quoting them: Task 8 measures the fps of a
GLES app and proves the window is not black, and neither is possible without a GPU and a
display. A cloud VM without a GPU therefore covers only part of M0.

## 2. Host options

| Option | Good for | Notes |
|---|---|---|
| Physical Linux laptop or desktop | the whole of M0 | fewest surprises; the GPU and display are already there |
| A VM on a hypervisor with nested virtualization | Tasks 1-8 if the GPU is passed through | check `/dev/kvm` inside the VM, not on the host |
| Cloud VM without a GPU | Tasks 2-7 only | Tasks 8 and 11 cannot be completed; do not claim the gate from here |
| WSL2 | not used | nested virtualization for WSL2 requires Windows 11; the current machine is Windows 10 |

Nested virtualization availability at cloud providers changes and is not verified for this
project. The only valid evidence is `/dev/kvm` opening inside the machine that will be used.

## 3. Bootstrap

```bash
git clone https://github.com/Raka-Mahendra/Serapis.git ~/serapis
cd ~/serapis
./tools/m0/preflight-linux.sh
```

The script does not change the system. It prints `ok`, `FAIL`, or `note` per requirement,
then prints the fix commands for Debian/Ubuntu, Fedora, and Arch. Repeat until it exits 0.

After that:

```bash
cargo xtask ci
```

Expected: `fmt`, `clippy`, tests, the documentation checks, and the language check all pass. If
this fails, the failure comes from the scaffold or the toolchain rather than M0, so fix it first.

## 4. Moving the work

| Item | How |
|---|---|
| Repository | `git clone` on the Linux host; do not copy `target/` from Windows |
| Cuttlefish image | download it directly on the Linux host from <https://ci.android.com>; record the build ID |
| Evidence files | written on the Linux host, then committed and pushed from there |
| Numbers | only numbers produced by this host may be recorded as project numbers |

Large files stay out of git: `run/` is already ignored, and so are `*.img`, `*.qcow2`,
`*.iso`, `*.log`.

## 5. Order once the host is ready

1. `./tools/m0/preflight-linux.sh` exits 0.
2. `cargo xtask ci` passes.
3. Task 1: pin crosvm, record `crosvm run --help`, write `docs/reference/crosvm-flags.md`.
4. Task 2: Cuttlefish baseline; save one crosvm argv line that is known to boot.

Do not start Task 2 before Task 1 is done: without a pinned SHA, the reference argv cannot
be tied to any version.

## 6. History

| Date | Change |
|---|---|
| 2026-12-01 | Written after the §0 check failed because there was no Linux host |
