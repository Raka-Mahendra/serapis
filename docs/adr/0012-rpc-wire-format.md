# 0012 - The RPC wire format over `hvc3`

- **Date:** 2026-12-05
- **Status:** Accepted
- **Clarifies:** the transport row of [control-api.md](../reference/control-api.md) and the framing and boot rows of [boot-properties.md](../reference/boot-properties.md)
- **Related:** [ADR-0004](0004-hvc-control-channel.md), [ADR-0010](0010-console-port-layout.md), the [M0-M1 review](../evidence/2026-12-05-m0-m1-review.md)

## Context

[ADR-0004](0004-hvc-control-channel.md) settled that host-to-guest RPC rides the multiplexed
`hvc3` virtio-console channel, not vsock. The first draft of
[control-api.md](../reference/control-api.md) then named the serialization "gRPC/HTTP2 over
the `hvc3` channel", and [boot-properties.md](../reference/boot-properties.md) described the
`hvc3` framing as "length + checksum" and the `hvc4` events as "JSON lines".

M1 Task 6 implemented the envelope and Task 7 the agent, and neither matched those rows:
`crates/serapis-agent-protocol` frames `[u32 LE length][kind: u8][payload]` with JSON payloads,
no checksum, and `hvc4` carries the same binary frames. The M1 methods are also a subset of the
documented API. The review in [the M0-M1 review](../evidence/2026-12-05-m0-m1-review.md) found
the reference files and the code disagreeing (P1-P6). A reference file under `docs/reference/`
is a public interface, so correcting it needs this ADR, not a quiet edit.

## Decision

1. **One frame format on `hvc3` and `hvc4`.** A frame is a little-endian `u32` length that
   covers the kind byte and the payload, then a one-byte kind, then the payload. The maximum
   frame is 1 MiB (`MAX_FRAME_BYTES`). Kinds are `RpcRequest`, `RpcResponse`, `Event`, `Log`
   and `Heartbeat`.
2. **The payload is JSON, not gRPC/HTTP2.** An HTTP/2 stack is heavy for a byte stream and no
   M1 method needs streaming multiplexing; the length prefix already gives framing. gRPC stays
   a v1.5+ option if the surface grows to need it.
3. **No checksum.** virtio-console is a reliable in-process channel; the length prefix plus
   JSON parsing catch a desync, and a checksum was never implemented. A corrupt frame is a
   bug, not a transport condition.
4. **The boot order is `boot_completed` first.** The guest agent writes `boot_completed` on
   `hvc4` when it is serving, the supervisor waits for it, and only then runs the token
   handshake on `hvc3`. This supersedes the "agent listening, then `getStatus`" order in the
   first draft, which the raw-mode work replaced (`docs/plans/2026-12-01-m1-single-window.md`
   revision history, 2026-12-04).
5. **M1 ships a method subset.** `get_status`, `launch_app`, `get_screenshot` and
   `install_package` (as `begin`/`chunk`/`commit`) are implemented. The remaining methods in
   `control-api.md` are the v1 target, and every command in `cli.md` §2 that depends on them
   is still open in M1.

## Consequences

- `control-api.md` and `boot-properties.md` are corrected to match the shipped protocol; the
  transport row no longer says gRPC/HTTP2 and the frame rows no longer say checksum.
- The M1 method subset is explicitly partial, so a reader cannot mistake the table for a claim
  that every method exists.
- The graphics `androidboot.hardware.*` properties come from the image, not the host; the host
  sets only `serapis_profile` and `serapis_gpu_mode`. This matches ADR-0011 (the host has no
  per-OS graphics path wired yet) and `crosvm-flags.md`.
- The missing `--no-usb`, `--no-smt`, `--vsock` and the `type=unix-stream`/`type=sink` console
  forms are added to `crosvm-flags.md`, since that file claims to be the only permission to
  use a flag.

## Rejected alternatives

| Alternative | Reason |
|---|---|
| Keep gRPC/HTTP2 | needs an HTTP/2 implementation in the guest for no M1 benefit; the framed JSON already ships and is tested |
| Add a checksum to the frame | not implemented, and virtio-console is reliable; it would be a format change for no measured failure |
| Move the control channel to vsock | [ADR-0004](0004-hvc-control-channel.md) rejects vsock on the mandatory path; `vsock_cid` stays an explicit, non-default debug option |
| Keep the docs as the target and call the code wrong | the code matches the M1 plan and its live evidence; the docs were the stale side |
