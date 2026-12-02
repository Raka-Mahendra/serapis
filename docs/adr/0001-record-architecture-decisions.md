# 0001 - Recording architecture decisions

- **Date:** 2026-12-01
- **Status:** Accepted

## Context

This project will face decisions that are expensive to reverse: choosing a hypervisor,
defining the boundary between host and guest, choosing a distribution method, and setting
the license posture. Without a record, the reasoning behind those decisions is lost within
months, and the same discussion is repeated by new contributors, or worse, an old decision
is reversed without anyone realizing its consequences.

The design document (`docs/design/`) explains the system as it is. It is not designed to
hold the history of alternatives that were already rejected.

## Decision

Every significant architectural, legal, or process decision is recorded as one ADR file in
`docs/adr/`, numbered in sequence, with three sections: **Context**, **Decision**,
**Consequences**.

ADRs are never deleted. A decision that changes produces a new ADR with status
`Supersedes 000N`, and the old ADR changes status to `Superseded by 000M`.

ADRs are written in the same language as the design document (English), are short, and
name the rejected alternatives with their reasons.

## Consequences

- The history of "why" stays readable even if the code changes completely.
- New contributors can understand the constraints without having to interview the maintainer.
- It adds a small burden to every major decision. That is the intent: it forces decisions
  to be made consciously, not as a side effect.
- Some decisions already stated in the design document (D1-D8, L1-L8) are not duplicated
  here. An ADR is written when there is a consideration that does not fit there.
