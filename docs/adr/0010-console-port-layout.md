# 0010 - The virtio-console layout uses twenty ports

- **Date:** 2026-12-03
- **Status:** Accepted
- **Amends:** the implementation note in [ADR-0004](0004-hvc-control-channel.md) that five `--serial` flags create five channels. The logical contract for `hvc0` to `hvc4` does not change.
- **Related:** [ADR-0009](0009-host-sensors-service.md), [M0 Linux evidence section 8.9](../evidence/2026-12-01-m0-linux.md), [crosvm flag reference](../reference/crosvm-flags.md)

## Context

ADR-0004 fixes five logical control channels, `hvc0` to `hvc4`, and its implementation note
says that five channels are created with five `--serial` flags. The M0 direct boot measured a
different physical requirement: the guest sensors sub-HAL opens `/dev/hvc18` for control and
`/dev/hvc19` for data, and the kernel numbers the devices in virtio-console port order.

| Fact | Measurement | Evidence |
|---|---|---|
| The guest numbers `/dev/hvcN` in port order | with five ports the guest only had `hvc0` to `hvc4`; `open()` on `hvc18` failed | [M0 Linux evidence section 8.9](../evidence/2026-12-01-m0-linux.md) |
| The sensors sub-HAL needs ports 18 and 19 | a probe routed all twenty ports to files; `port19.out` held the 20 byte `list-sensors` frame | same section |
| Twenty ports are enough for boot | `sys.boot_completed=1` at 292.98 s once the host answered on `hvc18`/`hvc19` | same section |
| The extra consoles move the block disks | the narrow `boot_devices` list failed with `realpath failed: /dev/block/by-name/super`; the list now covers `00:01.0` to `00:1f.0` | same section |

The five logical channels still exist and keep their meaning. The physical port count is the
part that changes.

## Decision

Serapis creates twenty virtio-console ports in every profile. Ports 1 to 5 carry the five
logical channels from ADR-0004, ports 6 to 18 are sinks, and ports 19 and 20 carry the sensors
service from ADR-0009.

| Guest device | `--serial num` | Content | Direction | M0 state |
|---|---|---|---|---|
| `hvc0` | 1 | kernel log and console | guest to host | wired |
| `hvc1` | 2 | emergency serial console | two-way | sink; M1 must wire it |
| `hvc2` | 3 | `logcat` | guest to host | wired |
| `hvc3` | 4 | agent RPC | two-way | sink; M1 must wire it |
| `hvc4` | 5 | events: boot complete, app start/stop, focus | guest to host | sink; M1 must wire it |
| `hvc5` to `hvc17` | 6 to 18 | reserved sink | n/a | sink |
| `hvc18` | 19 | sensors control | two-way | wired to `sensors_host.py` |
| `hvc19` | 20 | sensors data | two-way | wired to `sensors_host.py` |

Rules:

1. The launcher emits ports 1 to 20 in ascending order. The guest device is `hvc{num-1}`; the
   `num` value alone is not the address.
2. All twenty ports exist even when a channel is unused, because the guest opens `hvc18` and
   `hvc19` by index.
3. `hvc0` to `hvc4` stay reserved for the ADR-0004 roles and are not reused for other traffic.
4. `hvc18` and `hvc19` stay reserved for the sensors service in ADR-0009.
5. `boot_devices` covers the PCI range `00:01.0` to `00:1f.0`.
6. A profile may not reduce the port count or move a logical channel without a new ADR.

## Consequences

- The M0 five-channel gate stays true for the logical channels, but five ports are not enough
  to boot. M1 and later profiles use twenty.
- M1 Task 7 must wire `hvc3` for the Guest Agent. The supervisor must wire `hvc1` and `hvc4`.
  M0 only proves that the devices exist, because `tools/m0/boot_direct.sh` sends ports 2, 4 and
  5 to sinks.
- Every extra port can shift PCI numbering, so the block device list stays wide instead of
  naming only the Cuttlefish slots.
- The sentence "Five channels are created with five `--serial`" in ADR-0004 is superseded by
  this ADR. The sentence that the channel number is a contract still stands.

## Rejected alternatives

| Alternative | Reason |
|---|---|
| Five ports only | measured failure: the guest cannot open `hvc18`, and boot never completes |
| One port with a stream id | the ADR-0004 fallback cannot serve the sensors HAL's fixed `hvc18`/`hvc19` without a guest-side change |
| Patch the image sensors HAL to use `hvc3` | changes the stock AOSP image; the product path uses the unmodified Cuttlefish image |
