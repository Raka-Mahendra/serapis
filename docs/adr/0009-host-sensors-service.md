# 0009 - Host sensors service for the Cuttlefish guest

- **Date:** 2026-12-02
- **Status:** **Proposed**, with an M0 implementation in `tools/m0/sensors_host.py`; the M0 boot reaches `sys.boot_completed`
- **Clarifies:** the "no Cuttlefish host service" rule recorded in the [M0 Linux evidence](../evidence/2026-12-01-m0-linux.md) section 8.8
- **Related:** [ADR-0004](0004-hvc-control-channel.md), [crosvm flag reference](../reference/crosvm-flags.md), [sensors protocol research](../research/2026-12-02-cuttlefish-sensors-protocol.md), [M0 evidence section 8.9](../evidence/2026-12-01-m0-linux.md)

## Context

The direct kernel boot replaced U-Boot so the product path has no GPL bootloader and no TPM
oemlock service. It mounted `system`, `vendor` and the dlkm partitions with dm-verity, started
zygote and SurfaceFlinger, and ran `bootanim`, but `sys.boot_completed` was never set.

Measured cause: `vendor.sensors-hal-multihal` aborts with SIGABRT about 2 s after start,
`android.hardware.sensors.ISensors/default` never registers, and `system_server` retries that lazy
service once a second. The Cuttlefish guest sub-HAL opens `/dev/hvc18` for control and `/dev/hvc19`
for data, and aborts when no host answers `list-sensors`.

This raises the same question the U-Boot path raised: the image expects a host half. Serapis can
supply it, or change the image.

## Decision

Serapis implements its own host sensors service as a process separate from the VMM:

| Part | Decision |
|---|---|
| Transport | Two virtio-console ports, `num=19` control and `num=20` data, each wired to a FIFO pair with crosvm `path=` (guest to host) and `input=` (host to guest) |
| Port count | All twenty virtio-console ports exist, because the guest numbers `/dev/hvcN` in port order and only then are `/dev/hvc18` and `/dev/hvc19` created |
| Framing | The Cuttlefish `RawMessage`: 8 byte header (`command:31`, `is_response:1`, `payload_size`), then the payload |
| M0 reply | `list-sensors` is answered with mask `0`, the service registers with zero sensors, and `time:`, `set-delay:` and `set:` frames are drained |
| Product location | M0 uses `tools/m0/sensors_host.py`; the product service belongs in the supervisor crate under the workspace `unsafe_code = "deny"` lint |
| Sensors later | Simulated samples are an M1 concern and are not part of this decision |

## Alternatives

| Alternative | Why not |
|---|---|
| Reuse the Cuttlefish `sensors_simulator` | It is the host half Serapis is replacing; depending on it keeps the Cuttlefish host dependency that the direct boot removed |
| Remove the sensors HAL from the vendor image | It modifies the image Serapis is trying to run as shipped, and ties the fix to one image build |
| Gate Task 8 on a window instead of `boot_completed` | It changes the M0 gate and leaves `system_server` retrying a missing HAL |

## Consequences

- A new host component exists. It reads a guest-controlled byte stream, so it treats frames as
  untrusted: the payload size is capped before allocation, and a malformed frame ends the channel
  instead of growing memory.
- The twenty-port layout and `androidboot.boot_devices` are coupled. The extra console devices push
  the block disks above PCI slot 09, so the current list covers `00:01.0` to `00:1f.0`. M1 should
  pin the block device address or replace this list with a mechanism that does not depend on the
  number of virtue devices.
- Zero sensors means sensor dependent CTS tests fail. That is acceptable for M0 and must be
  revisited before any release claim.
- The service is testable without a guest: the frame codec takes bytes and returns bytes.

## Evidence

| Claim | Evidence |
|---|---|
| The guest aborts without a host | `vendor.sensors-hal-multihal` SIGABRT in the kernel log; section 8.9 |
| The guest uses `hvc18` and `hvc19` | A probe routed all twenty ports to files; `port19.out` held a 20 byte frame containing `list-sensors` |
| Mask `0` is enough for boot | `sys.boot_completed=1` at 292.98 s, followed by `time:` and `set-delay:200` in the sensors log |
