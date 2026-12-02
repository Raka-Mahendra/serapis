# 0005 - Snapshot as a separate mode, not a default feature

- **Date:** 2026-12-01
- **Status:** Accepted
- **Changes:** design document §1, §2 (M1), §3.1, §4, and R6

## Context

The initial design made snapshot/restore the startup mechanism: "Startup =
snapshot/restore", target "resume < 3 seconds", and a snapshot taken automatically
after the first boot. Snapshot was also named as part of the developer iteration flow
(ADR-0003).

Three sources cancel the assumption that snapshot can be the default path.

1. The Cuttlefish documentation states that snapshot is supported only on x86_64,
   **virtio-fs must be disabled** while taking a snapshot, and **only the
   `guest_swiftshader` GPU mode** is supported. Accelerated graphics modes are not
   supported.
2. The crosvm documentation calls snapshot "highly experimental", "100% not supported",
   supports only a very limited set of devices, and calls the format "not stable": a
   directory holding CBOR files per component.
3. crosvm states that restore into a running VM is "not supported, and may never be";
   the supported approach is to create a new VM from the snapshot.

The combination Serapis has already locked in (gfxstream + virtio-fs + snapshot)
cannot live in one configuration today. Promising it as the default startup means
promising something that cannot be shipped.

## Decision

Snapshot is treated as a **separate compatibility mode**, not an always-on feature.

| Mode | Graphics | virtio-fs | Snapshot | Used for |
|---|---|---|---|---|
| **Accelerated** (default) | gfxstream | yes | no | normal use, performance |
| **Snapshot** (special) | `guest_swiftshader` | no | yes | automated tests, demos, clean initial state |

Binding rules:

1. **Cold boot is the default path.** There is no boot-time promise from a snapshot.
2. **Snapshot is offered only when the graphics mode and virtio-fs are compatible**,
   and the UI states that enabling it disables graphics acceleration and file sharing.
3. **The snapshot is versioned by Serapis itself** (schema number + image hash + kernel
   hash + configuration hash). A snapshot from another version is rejected, not tried.
4. **No portability promise** for snapshots between Serapis releases.
5. **Developer iteration does not depend on snapshot.** The fast path is
   `adb install -r` without rebooting the guest, not VM restore.

## Rejected alternatives

**Keep snapshot as the default path and sacrifice gfxstream.** That reverses the
project priority: accelerated graphics is the reason this product exists, while a 3
second boot time is a convenience. Trading the first for the second is a sequencing
error.

**Delay the entire feature until crosvm supports it.** Snapshot is still useful for
automated tests and demos, which do not need accelerated graphics. Holding it back
until it is perfect means losing a tool that can be used now.

## Consequences

- The boot time target changes from "resume < 3 seconds" to **cold boot < 15 seconds
  until the first screen appears** on the target machine, measured in M0 and turned
  into a number in M1.
- The "idle RAM < 3 GB" metric stays, but is measured after cold boot, not after
  restore.
- Doze (3 minutes idle) stays, but doze is not snapshot: it only pauses the vCPU and
  freezes the display. It is not blocked by the limitations above.
- The L4 test flow that uses snapshot must state its graphics mode explicitly.
- R6 changes: from "snapshot bound to image hash" to "snapshot only in a compatible
  mode, bound to schema version and hashes".
- If crosvm later supports snapshot on rutabaga/gfxstream, this decision is reviewed
  through a new ADR, not by editing this file.
