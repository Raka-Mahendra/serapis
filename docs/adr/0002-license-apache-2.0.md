# 0002 - Apache-2.0 license

- **Date:** 2026-12-01
- **Status:** Accepted

## Context

Serapis is a system-level compatibility layer that will:

- link crosvm (BSD-3-Clause) and gfxstream (Apache-2.0)
- run a Linux kernel (GPL-2.0-only) inside a VM
- deal with graphics, GPUs, and video codecs, an area with real patent exposure
- need to be adopted by Linux distributions, device vendors, and possibly commercial
  products to be useful

Three candidates were considered: **MIT**, **Apache-2.0**, **GPL-3.0**.

## Decision

The project is licensed under the **Apache License 2.0**.

Reasons, ordered by weight:

1. **Explicit patent grant (Section 3).** MIT provides no patent grant at all. For a
   project that touches video decoding, GPU composition, and virtualization, that gap is
   not theoretical. Apache-2.0 grants patents from every contributor, and revokes the grant
   if that contributor sues the project.
2. **Trademark clause (Section 6).** Directly aligned with decision L4: the project must
   not imply affiliation with Google. MIT does not address this.
3. **Dependency compatibility.** BSD-3, Apache-2.0, and MIT are all one-way compatible with
   Apache-2.0. The GPL-2.0 on the kernel stays on the VM side and does not touch the host
   code, because of the same process and syscall boundary that makes Android itself lawful.
4. **Adoption.** A compatibility layer is only useful if it is used. GPL-3.0 prevents
   distributions and vendors from integrating it without opening their entire product,
   exactly what made Wine choose LGPL rather than GPL.

## Rejected alternatives

**MIT.** The simplest, but it provides no patent grant and has no trademark clause. Its
simplicity does not outweigh the risk it leaves on a project that contains codecs and
graphics drivers.

**GPL-3.0.** The right choice if the primary goal were preventing proprietary forks.
However, the core copyleft obligation of this project is already partly met through the
GPL-2.0 kernel, while GPL-3.0 would narrow adoption significantly. The project does not
choose a license to force, but to make things easier.

## Consequences

- All contributions come in under Apache-2.0 (inbound = outbound). There is no CLA; a DCO
  sign-off is enough.
- The `NOTICE` file must accompany every redistribution (Section 4d), and third-party
  attribution is maintained in `ATTRIBUTION.md`.
- The GPL-2.0 obligation on the kernel stands on its own and is met through publishing the
  source and build script, per design document §9.3 (L2).
- This license can be reviewed if the project direction changes, through a new ADR, not an
  edit to this ADR.
