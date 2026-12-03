# 0008 - User-mode network mechanism for v1 and the developer bridge

- **Date:** 2026-12-01
- **Status:** **Accepted for the Linux path** (Q1, Q3, Q5). Q2, Q4 and Q6 are deferred to v1.5 with [ADR-0011](0011-m1-scope-after-m0.md). The Windows path stays closed.
- **Clarifies:** decision D5 in the [design document §0](../design/2026-12-01-serapis-design.md) and Task 4 in the [M0 plan](../plans/2026-12-01-m0-feasibility.md)
- **Related:** [ADR-0003](0003-developer-first.md), [ADR-0004](0004-hvc-control-channel.md), [crosvm flag reference](../reference/crosvm-flags.md)

## Context

Decision D5 requires a *user-mode NAT (slirp)* network with no admin/UAC rights and no
system TAP driver, while [ADR-0003](0003-developer-first.md) and M0 Task 4 require an
`adb` bridge from host to guest.

On the pinned `crosvm` binary `80376d9fc557e3d6a43de84f43a93e49e535d5dd`, the initial
assumption of `--net slirp` does not exist on either OS. Facts verified directly from the
source code, the CLI help, and tests on `serapis-m0-linux`:

| Platform / source | Measured finding | Source / evidence |
|---|---|---|
| `--net` in `crosvm` | `#[cfg(all(unix, feature = "net"))]`; accepts only `tap-name=...`, `tap-fd=...`, or `host-ip=...,netmask=...,mac=...` | `src/crosvm/cmdline.rs:1483-1528`, `crosvm run --help` |
| `slirp` outside Windows | Rejected at compile time: `compile_error!("Unsupported platform (slirp supported only on Windows)")` | `net_util/src/slirp/sys.rs:8-10` |
| `--vhost-user` on Linux | Available (`type=net,socket=...`), but the Ubuntu 24.04 `passt` package (`0.0~git20240220.1e6f92b-1`) does **not** have `--vhost-user` | `crosvm run --help` lines 771-778; `passt --help` |
| `unshare -Urn` + `slirp4netns` + `--net tap-fd` on Linux | An ordinary user without root opens `tap0` + `br0` + `slirp4netns --api-socket=...`; `add_hostfwd` (`127.0.0.1:16520` to `10.0.2.15:5555`) serves TCP `serapis-tapfd-ok` and `ping 10.0.2.2` reports `0%` loss (`1,046 ms`) | Direct test on `crosvm 80376d9` + GKI `6.12.74` on `serapis-vm` |
| Windows `run-mp` + `run-slirp` | `crosvm run-mp` launches the child processes `run-slirp` and `device net` (`10.0.2.0/24`, DNS `10.0.2.3`, DHCP `10.0.2.4`) automatically, without admin | `src/crosvm/sys/windows/broker.rs:639-650, 1437-1539`, `net_util/src/slirp/sys/windows/handler.rs:697-736` |
| Windows `run-slirp` limit | `SlirpStartupConfig` does not contain `hostfwd` configuration, and `create_slirp_context` does not call `add_hostfwd` | `net_util/src/slirp/sys/windows.rs:342-347`, `handler.rs:631-739` |
| Cuttlefish (Task 2) | Uses 2x `--net=tap-name=cvd-{m,e}tap-01` owned by the `cvdnetwork` group plus `--vsock=cid=3` + `socket_vsock_proxy` (`6520` to `5555`) | [M0 Linux evidence](../evidence/2026-12-01-m0-linux.md) |

## Decision

Separate the two network functions, **guest outbound NAT** and the **developer bridge
(`adb`)**, with a per-OS mechanism that uses built-in capability without admin rights:

| Requirement | Linux (KVM) | Windows (WHPX) | Note |
|---|---|---|---|
| Guest outbound NAT (internet/LAN) | The Supervisor creates the namespace `unshare -Urn` (`tap0` + `br0`), runs `slirp4netns --configure --api-socket=...`, then passes the FD to `crosvm run --net tap-fd=<fd>` | The Supervisor runs `crosvm run-mp` so the internal broker starts `run-slirp` + `device net` (`10.0.2.0/24`) | Neither path needs root/UAC or a system TAP driver |
| Developer bridge (`adb` host to guest) | `slirp4netns` API `add_hostfwd` on `127.0.0.1:<port>` to `10.0.2.15:5555` | v1.5: a loopback TCP tunnel over the `hvc3` channel / `Guest Agent` ([ADR-0004](0004-hvc-control-channel.md)), **or** a small patch to `SlirpStartupConfig` to call `slirp_add_hostfwd` | `adb` is bound to `127.0.0.1` only, not `0.0.0.0` |
| Host prerequisites | `kernel.apparmor_restrict_unprivileged_userns=0` on Ubuntu 24.04+ (same as Cuttlefish) | `crosvm.exe` built with default features (`net` + `slirp`) and `libslirp-0.dll` available next to the binary | - |

Supplementary rules:

1. **No listener on an external network interface.** Both `add_hostfwd` (`slirp4netns`)
   and the `adb` proxy always bind to `127.0.0.1`.
2. **Validate the userns prerequisite on Linux.** If the kernel or AppArmor does not
   allow a user namespace, the Supervisor fails fast with a clear diagnostic message
   instead of falling back silently to a networkless mode.
3. **The `LaunchSpec` contract changes for the Linux path only.** The Windows path stays
   closed until Q6 is settled.

The Windows column of the table above is deferred by ADR-0011. The measurement below closes it
for M1.

## Measurement update (2026-12-03): the Windows net backend does not start

| Fact | Measurement | Evidence |
|---|---|---|
| WHPX build with `net` and `slirp` | the broker starts a vhost-user net backend even with no `--net`, then `vu-net ... Backend device disconnected early` and `start_device subcommand failed` | [Windows evidence section 6](../evidence/2026-12-01-m0-windows.md), attempt 3 |
| Build without `net` and `slirp` | the guest reaches gralloc, `bootanim`, zygote and `system_server` | same section, attempt 4 |
| Build with `net` but without `slirp` | rejected at compile time: `Net device without slirp not supported on windows` | same section, attempt 3 notes |

Q4's recommendation (a) is therefore not available on pin `80376d9`: the Windows `slirp` path
crashes before the guest starts. Windows outbound NAT is reopened and moves to v1.5. The `hvc3`
tunnel (Q2) is the only Windows bridge that does not need the net device, and it is also
unmeasured.

## Rejected alternatives

| Alternative | Reason for rejection |
|---|---|
| **External `vhost-user-net` backend** (`--vhost-user type=net,socket=...` or `passt --vhost-user`) | The Ubuntu 24.04 `passt` package does not provide `--vhost-user`; building or bundling a `vhost-user-net` daemon yourself doubles the complexity of the virtio-net protocol + TCP/IP stack on both OSes, when `slirp4netns --api-socket` + `--net tap-fd` (Linux) and `run-slirp` (Windows) already exist |
| **Persistent TAP device + NAT on the host** (host `ip tuntap` / `cuttlefish-base` / Windows TAP driver) | Requires root/`CAP_NET_ADMIN` or an administrator-privileged installer (UAC), violating decision D5 |
| **`vsock` + `socket_vsock_proxy`** (the Cuttlefish pattern) | Violates [ADR-0004](0004-hvc-control-channel.md) because `/dev/vhost-vsock` is not available on Windows |

## Consequences

- **Before Task 4:** `crates/serapis-hypervisor/src/lib.rs` and the test
  `argv_never_emits_net_because_crosvm_needs_a_tap` are not changed.
- **After acceptance:**
  - `LaunchSpec` on Linux accepts the `tap-fd` descriptor from the Supervisor when
    `NetMode::Slirp` is active and emits `--net tap-fd=<fd>`.
  - `LaunchSpec` on Windows uses the `run-mp` subcommand for non-headless profiles that
    need networking (`slirp`). This bullet is deferred: the measured build crashes in the net
    backend (Q6).
  - The Linux `tap-fd` path is implemented in the M1 supervisor when the first profile
    enables `NetMode::Slirp`; the host forward for `adb` is part of the M1 developer bridge
    (Task 12).

## Questions and answers

The Linux answers below are accepted for M1. The Windows answers wait for v1.5, and they
determine the Windows contents of `LaunchSpec` when that milestone starts.

| # | Question | Options | Recommendation |
|---|---|---|---|
| Q1 | Is the Linux path `unshare -Urn` + `slirp4netns` + `--net tap-fd` approved? | (a) yes; (b) no, find another path | **(a)**, the only path proven to work without root on the pinned binary |
| Q2 | For `adb` on Windows in v1.5, use an `hvc3`/`Guest Agent` tunnel or patch `hostfwd` in `run-slirp`? | (a) `hvc3` (consistent with ADR-0004, does not change crosvm); (b) patch `run-slirp` (usable sooner, carries a pin patch) | **(a)**, avoids a crosvm fork, and `adb` stays one path on both OSes when v1.5 resumes |
| Q3 | If the userns is blocked by AppArmor, should the Supervisor fail fast or fall back to a networkless mode? | (a) fail fast with diagnostics; (b) silent fallback | **(a)**, rule 2 above; a missing network with no message produces a bug that is hard to trace |
| Q4 | May the Windows `net_util` `slirp` be treated as a release prerequisite (`libslirp-0.dll` bundled)? | (a) yes, bundled; (b) no slirp on Windows v1 | **blocked** on pin `80376d9`: the backend crashes (see the measurement update). Reopen in v1.5 |
| Q5 | May the Linux `LaunchSpec` code start as soon as Q1 and Q3 are answered? | (a) yes; (b) wait until the guest boot passes | **(a)**, this ADR and the guest boot do not depend on each other; the boot was blocked by the sensors service, not by networking. Only the Linux path starts |
| Q6 | Is Windows outbound NAT blocked until the net backend starts on WHPX? | (a) yes, block it; (b) find another backend | **(a)**, measured crash; revisit in v1.5 |

Q1, Q3 and Q5 are accepted for M1. Q2, Q4 and Q6 move to v1.5. `LaunchSpec::argv()` may emit
`--net tap-fd=<fd>` on Linux only. The Windows path stays closed, and
`argv_never_emits_net_because_crosvm_needs_a_tap` becomes a Linux-only guard when Task 4
starts.
