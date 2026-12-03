# 0011 - M1 scope and entry conditions after the M0 gate

- **Date:** 2026-12-03
- **Status:** Accepted
- **Clarifies:** the M1 prerequisites and the "Two OSes" row of the [M1 plan](../plans/2026-12-01-m1-single-window.md), and the M0 verdict
- **Related:** [ADR-0006](0006-shell-egui.md), [ADR-0007](0007-window-ownership.md), [ADR-0008](0008-network-mechanism.md), [ADR-0009](0009-host-sensors-service.md), [ADR-0010](0010-console-port-layout.md), [design section 2](../design/2026-12-01-serapis-design.md)

## Context

The M0 gate returned fail on three of its six rows. The M1 plan opens with the rule that M1
starts only after the M0 gate passes, and that the plan is revised first if v1 stays Linux only.
The M1 exit gate also asks for two OSes and a home screen in under 15 s.

| Gate | Requirement | Measured | Cause |
|---|---|---|---|
| Boot Android | `boot_completed` < 90 s | 292.98 s on the 2D backend, 294.33 s on gfxstream | nested VirtualBox VM with 4 vCPU and 2 GB for the guest |
| gfxstream fps | window updates, >= 15 fps | window content, but the host frame never changes; guest HWUI render 7.4 fps | llvmpipe on Xvfb; no GPU passed to the guest |
| Windows v1 | boot plus gfxstream within 5 working days | WHPX reaches gralloc, `bootanim`, zygote and `system_server`, but not `sys.boot_completed`; gfxstream not built | zygote restarts at 480 s and 706 s; the net backend crashes when built |

Two more facts changed the environment after the measurements:

1. The Linux VM `serapis-m0-linux` lost `/dev/kvm` after Hyper-V was enabled, because nested
   VT-x is off. No VM can run on that host until Hyper-V is disabled or the work moves to
   another host.
2. The Windows build cannot include `net` and `slirp` on pin `80376d9`: the broker starts a
   vhost-user net backend even with no `--net`, and the backend disconnects. Building without
   both lets the guest boot. This contradicts ADR-0008 Q4.

## Decision

1. M1 acceptance is Linux x64 only, on a non-nested KVM host that exposes a GPU to the guest.
   Windows 10/11 x64 become v1.5, a separate milestone after M1, with its own gate. This follows
   the kill criterion already written in the design: if gfxstream does not embed on Windows,
   v1 is Linux only and Windows becomes v1.5. The WHPX evidence was measured on Windows 10 22H2
   (build 19045), so Windows 10 x64 is in scope and the numbers apply to it.
2. M1 measurements for boot time, frame rate and input latency run on that host. The nested
   VirtualBox numbers stay in the M0 record and are not M1 numbers.
3. The Windows-only M1 prerequisites leave M1: `--shared-dir` on Windows, Windows outbound NAT,
   WHPX gfxstream, and the Windows `adb` tunnel. They return with v1.5.
4. gfxstream stays the shipping backend. Virgl or software rendering is not adopted until the
   fps gate is re-measured on the GPU host. If that measurement fails, a new ADR chooses the
   fallback.
5. The M1 "Two OSes" exit row becomes "Linux acceptance plus a recorded Windows deferral". The
   other M1 gate numbers are unchanged.
6. M1 tasks 1, 2, 3, 6, 9 and 13 need no VM and may start once ADR-0010 and this ADR are
   accepted and ADR-0008 is accepted for the Linux path. Task 7 can start, but its proof needs
   the KVM host. Tasks 4, 5, 8, 10, 11, 12 and 14 wait for that host.

## Consequences

- v1 is promised on Linux x64 first. The design, README and plans must say so.
- The Windows risk is deferred, not closed. The WHPX result is evidence of progress, not a v1
  claim.
- A KVM host with a GPU is now the critical path. Without it, only the pure Rust crates and the
  protocol codec can make progress.
- If the GPU host still fails the fps gate, the fallback ADR is written before M1 Task 10
  closes; the gate is not lowered.
- The Windows notes in the M1 plan stay as v1.5 references instead of being deleted.

## Rejected alternatives

| Alternative | Reason |
|---|---|
| Keep M1 as two OSes | no Windows `boot_completed`, no Windows gfxstream, no Windows file sharing, and no Windows net; M1 would fail its own acceptance for reasons M0 could not settle |
| Move Windows to QEMU now | unmeasured; a second hypervisor backend doubles M1 and has no boot evidence. QEMU stays an option inside v1.5 |
| Lower the boot, fps or latency gates | forbidden by the plan rules; the numbers were written before the measurements |
| Adopt software rendering now | the frozen window is a host renderer limit, not a guest renderer result; it would hide the gfxstream path that ships |
