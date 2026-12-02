# M4 plan: Linux container backend

> **Status: outline.** M4 is Linux only. It introduces a second backend, so its numbers can
> only be measured after M3 is done.

**Goal:** the same apps run on Linux with lower CPU overhead, using containers instead of a
VM, without adding GPL code from Waydroid.

**Estimated duration:** 4 weeks, part time.

---

## 1. Entry requirements

| Requirement | Reason |
|---|---|
| M3 done | the backend interface must already be proven on both OSes |
| `trait Hypervisor`/`trait Backend` stable | M4 adds a second implementation without redesigning the interface |
| The M1 acceptance tests can run automatically | M4 has to pass the same tests |

## 2. License limits

Waydroid is GPL-3.0. Only ideas and configuration file names may be taken; code must not be
copied, linked, or translated line by line. The implementation here is written from kernel
and container documentation (namespaces, `binderfs`, `ashmem`/`memfd`).

Before task 1 starts, the list of files read from Waydroid is recorded in the evidence file,
together with a statement that no code was copied.

## 3. What gets built

| Component | Responsibility |
|---|---|
| `serapis-backend-container` | a `trait Backend` implementation on top of namespaces and `binderfs` |
| `ContainerSpec` | the `LaunchSpec` equivalent: mounts, namespaces, capabilities |
| Kernel module discovery | check `binder_linux`, `ashmem_linux`/`memfd`, `binderfs` |
| Fallback | if a module is missing, report it and offer VM mode instead of failing silently |

## 4. Task list

| # | Task | Estimate | Completion evidence |
|---|---|---|---|
| 1 | Kernel prerequisite detection | 3 days | a JSON report naming the missing modules |
| 2 | `ContainerSpec` plus `argv` equivalent to `LaunchSpec` | 4 days | test: the same invariants as the VM |
| 3 | Mount the AOSP image as the container rootfs | 1 wk | a shell inside the container comes up |
| 4 | `binderfs` plus `memfd` for ashmem | 1 wk | one app runs |
| 5 | Bridge `hvc` to a Unix socket on the host | 4 days | the same codec is used unchanged |
| 6 | Graphics: the same path as M1, or software | 4 days | the window has content |
| 7 | Run the M1 acceptance tests on the container backend | 2 days | the acceptance table is filled in |
| 8 | Measure CPU overhead against the VM | 2 days | p50/p95 numbers for both |

## 5. Exit requirements

| Gate | Requirement |
|---|---|
| Functional | the M1 acceptance tests pass on the container backend |
| License | no GPL code copied; the list of files read is in the evidence |
| Overhead | idle CPU lower than the VM on the same machine, measured three times |
| Clear failure | a machine without the kernel modules gets a message naming them instead of a panic |

## 6. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| The `binder` module is not available on common distros | M4 only runs on some machines | early detection plus VM fallback |
| GPL license contamination | the project would have to change license | record what was read; review the diff before merging |
| The two backends drift apart | bugs appear in only one | the same acceptance tests for both |

## 7. Revision history

| Date | Change | Reason |
|---|---|---|
| 2026-12-01 | Initial outline | sets the license limits before exploration |
