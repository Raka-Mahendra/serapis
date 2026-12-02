# 0003 - The first user is the developer

- **Date:** 2026-12-01
- **Status:** Accepted

## Context

A compatibility layer can be aimed at two audiences with different needs:

**Ordinary users** need popular apps to run. That means Play Services, Google
accounts, push notifications, and commercial apps, which bring the risk of legal
redistribution, the Play Integrity fight, and a very broad support surface.

**Developers** need their own APK to run so they can test it. That means `adb`,
`logcat`, fast iteration, and control over the guest, with no Play Store at all.

Both demand different priorities, and doing both at once is not possible.

## Decision

**Developers are the first user. Ordinary users follow once v1 is stable.**

Consequence for execution order: M0 -> M1 -> M3 -> M4 -> M5. **M2 (Google layer)
leaves the critical path** and is done only if there is real demand, or after M5.

## Reasons

1. **The biggest risk leaves the critical path.** Play Integrity cannot be bypassed,
   GApps cannot be distributed. While the target is developers, those two problems
   without a technical solution do not need to be solved to ship something useful.
2. **Developers forgive shortcomings that ordinary users do not.** A single window,
   imperfect audio, or no Play Store is acceptable to someone testing their APK.
   Ordinary users will delete the app.
3. **Sharper feedback.** Developers report "gfxstream fails at 4K resize" or
   "vsock dies after suspend", reports you can act on directly. Ordinary users report
   "WhatsApp does not open".
4. **Easier distribution.** Developers download from GitHub. Ordinary users demand an
   installer, code signing, and support.

## Consequences

**Added to M1:**

- `adb connect` to the guest over loopback, not the network
- `logcat` streaming to the host terminal
- fast APK reinstall without rebooting the guest
- one CLI command: install + launch + screenshot

> **Revision 2026-12-01.** Two original items above no longer apply after the prior
> art research. The `adb` transport is not vsock but loopback inside the slirp NAT,
> because the control channel moved to virtio-console
> ([ADR-0004](0004-hvc-control-channel.md)). The item "snapshot/restore as part of the
> iteration flow" is withdrawn: snapshot is valid only in software graphics mode and
> without virtio-fs, while M1 uses both
> ([ADR-0005](0005-snapshot-as-separate-mode.md)). Fast iteration is achieved with
> `adb install -r`, not VM restore.

**What changes:**

- Error messages must be developer-grade: full logs, `trace_id`, diagnostic bundle,
  not sentences simplified for consumers.
- Documentation must contain the flow "test your APK on Serapis", not only "how to
  install".
- M2 is deprioritized, and if done later, its shape follows the BYO-Play decision in
  design document §9.10.

**What does not change:**

- Architecture. Developers and ordinary users use the same integration layer; only
  feature priority differs.
- Limits. Banking apps still will not work, for anyone.
