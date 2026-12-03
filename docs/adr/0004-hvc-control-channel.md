# 0004 - The host-guest control channel uses virtio-console, not vsock

- **Date:** 2026-12-01
- **Status:** Accepted
- **Supersedes:** the vsock assumption in design document §1, §3, and §6
- **Amended by:** [0010](0010-console-port-layout.md) for the physical port count. The five logical channels below are unchanged.

## Context

The initial design used one path for two different things: host to guest RPC (launch
app, clipboard, logcat) and host to VMM control (pause, snapshot, balloon), both over
vsock.

Two pieces of evidence cancel that assumption.

First, the crosvm documentation states that crosvm "assumes that the host has a vsock
device at `/dev/vhost-vsock`". That path exists on Linux. There is no documented
equivalent for a Windows host, and the WHPX backend itself is marked
"Tested upstream: no" on the crosvm hypervisor page. Building a control protocol on a
device that may not exist on either of the two target platforms is an unnecessary
risk.

Second, crosvm already provides `crosvm_control`, a library with a C header generated
at build time, as a "programmatic way to interface with crosvm as a substitute to the
CLI". That means VMM control does not have to be invented through argument parsing or
a custom protocol.

Cuttlefish, which runs crosvm on Linux, still does not use vsock for control: it
multiplexes virtio-console into channels with fixed numbers (`/dev/hvc0` for the
kernel log, `/dev/hvc2` for logcat, and so on).

## Decision

Two control planes are separated by owner.

**1. Host to guest: multiplexed virtio-console, fixed channel numbers.**

| Guest channel | Content | Direction |
|---|---|---|
| `hvc0` | kernel log | guest to host |
| `hvc1` | emergency serial console | two-way |
| `hvc2` | `logcat` | guest to host |
| `hvc3` | agent RPC (length framing + schema) | two-way |
| `hvc4` | events (boot complete, app start/stop, focus) | guest to host |

The channel number is a contract, not an implementation detail: it must be the same
in every release, because the PCI device numbering order can shift when another device
is added.

**2. Host to VMM: `crosvm_control`, not the CLI.**

Pause, resume, snapshot, and balloon settings use `crosvm_control.h` generated from
the crosvm build we link against. There is no CLI output parsing.

**3. No vsock on the mandatory path.**

Vsock may be added later as an extra path for Linux, but it must not become the only
path for any feature.

## Consequences

- The RPC protocol on `hvc3` must have its own framing (length + checksum), because
  virtio-console is a byte stream without a message boundary.
- `hvc3` has no "connection" concept like a socket: one channel, many requests in
  flight, so a correlation ID is mandatory in every message.
- `adb` to the guest no longer goes over vsock. For M1, `adb` is used over TCP inside the
  slirp NAT (`adb connect 127.0.0.1:<port>`), and listens only on the host loopback.
- The L2 tests (protocol without a VM) become more important, not less: framing on a
  byte stream is where bugs hide most easily.
- `hvc` is available on both hypervisors without extra configuration, so M0 no longer
  depends on vsock that may not exist on Windows.
- Design document §1, §3, and §6 are updated; R14 is added to the derived requirements
  list.

## Implementation notes (2026-12-01, crosvm `80376d9`)

The mechanism available in the crosvm CLI at that pin:

```text
--serial hardware=virtio-console,num=N,name=hvc<N-1>,type=file,path=PATH
```

- There is no `--virtio-console` flag. The product boot creates twenty ports with twenty
  `--serial` flags, because the guest sensors HAL opens `/dev/hvc18` and `/dev/hvc19`
  ([ADR-0010](0010-console-port-layout.md)). The five logical channels use ports 1 to 5.
- `num` is **accepted** up to `num=5` (even `num=9`) by the parser; the help text
  `num=(1,2,3,4)` is not a validator. Source: `run --help` and the parser test in
  [`docs/reference/crosvm-flags.md`](../reference/crosvm-flags.md) §4.
- The claim `/dev/hvc{num-1}` rests on the code only (`arch/src/serial.rs:214`).
  Port order in the guest is determined by driver enumeration, not by `num`. Therefore
  Task 6 **must** match `num` to `/dev/hvc*` before `hvc3` is used as the RPC channel.
- If that match fails, this ADR is not changed quietly: write the finding in the
  evidence file and propose a single channel with a stream ID, per M0 Task 6 Step 4.
