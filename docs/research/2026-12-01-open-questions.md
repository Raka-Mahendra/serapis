# Closing five open questions

Status: research complete. Date: 2026-12-01.
Replaces the table in §7.1 of the design document.

Each answer carries an evidence quality rating, because "we think" and "the source code
states" must not look the same in a document.

| Quality | Meaning |
|---|---|
| Verified | read directly from the source code or official documentation |
| Derived | an arithmetic or architectural consequence of a verified fact; no source states the number |
| Estimate | no data yet; the number is a hypothesis to be measured |
| No evidence yet | no source at all, either supporting or contradicting |

## 1. Does gfxstream run on crosvm + WHPX?

Answer: no evidence either way.

| Claim | Quality | Basis |
|---|---|---|
| The `whpx`, `gfxstream`, and `audio` features exist in the crosvm build; `win_audio` is a workspace dependency | Verified | the crosvm `Cargo.toml` defines the `gfxstream`, `whpx`, and `audio` features and registers `win_audio` as a path dependency |
| WHPX has not been tested upstream | Verified | crosvm hypervisor page: WHPX "Tested upstream: no" |
| Active gfxstream development is centered on Linux/KVM (Cuttlefish, ARCVM) | Derived | every public gfxstream integration found refers to KVM |
| Display and shared memory support on Windows lags | Estimate | no source states it; this is an inference from the test status |
| Booting Android with gfxstream on WHPX has never been publicly validated | Verified (negative) | no documentation, CI, or report found |

What changed: no decision. M0 is still the most dangerous point, and its kill criteria
(5 working days → QEMU or Linux only) still apply.

What was added: a list of failure modes M0 has to tell apart, because "gfxstream failed" is
too coarse a diagnosis to act on:

| # | Failure hypothesis | How to tell it apart |
|---|---|---|
| A | crosvm cannot create a rutabaga context on WHPX | rutabaga initialization log before guest boot |
| B | The context is created, but shared memory mapping fails | `--gpu` fails with a mapping error, not a context error |
| C | Context and memory work, present to the window does not | guest renders normally, `screencap` is correct, the host window is black |
| D | Everything works but performance is unusable | measured fps < 15 on a simple GLES app |

A, B, and C are different failures with different repair costs. M0 has to report which one it
hit, not just "it doesn't work".

## 2. What does a snapshot of an Android 15 image cost?

Answer: the size is dominated by the RAM dump, and that is arithmetic, not measurement.

| Component | Estimate | Quality | Basis |
|---|---|---|---|
| Guest RAM dump | ≈ `memory_mb` of the profile | Derived | a snapshot stores the guest RAM contents; a 3 GB profile → ~3 GB, 6 GB → ~6 GB |
| Disk overlay (userdata) | 0.5-2 GB after a clean boot | Estimate | no source; depends on guest activity |
| Base image | 3-4 GB | Estimate | AOSP x86_64 userdata/super image size |
| Total | ≈ 4-10 GB | Combined estimate | a range, not a number |

Important note: the claim "Android 15 requires at least X storage" does not support the
snapshot numbers. That is a device storage requirement, not the size of a VM dump. The numbers
above are derived from RAM size, not from a source.

What changed: the feasibility threshold. Snapshot stays a feature only if, when measured in
M4:

1. the total size is ≤ 1.5 × profile RAM, and
2. restore takes < 5 seconds on an SSD, and
3. it does not require a software graphics mode (the third condition is not met today;
   see [ADR-0005](../adr/0005-snapshot-as-separate-mode.md))

Since condition 3 already fails, snapshot stays off the critical path. Conditions 1 and 2 are
recorded so that if crosvm supports it later, the decision does not have to start from zero.

## 3. May AOSP CI artifacts be redistributed?

Answer: no. The conclusion is right, but the basis has to be stated honestly.

| Claim | Quality | Basis |
|---|---|---|
| AOSP build artifacts bundle kernel binaries under GPL-2.0-only | Verified | AOSP states that kernel patches are under GPLv2 with a system exception |
| Redistributing GPL binaries requires the corresponding source | Verified | the GPL copyleft terms |
| The `ci.android.com` terms of service forbid third-party redistribution | Not verified | no explicit statement found; only "for developer testing" context |
| Building our own is required for M5 | Derived | a consequence of the first two rows, not of the terms of service |

What changed: nothing. D8 is already limited to local development.

What was corrected: do not cite the CI terms of service as the basis. The defensible basis is
the GPL obligation on the kernel and the fact that CI builds do not include the corresponding
source. That argument stands on its own without an unproven claim about the terms of service.

## 4. Does crosvm audio have a Windows backend?

Answer: yes, and it is already inside crosvm, with no external daemon.

This is the only one of the five whose answer overturns an assumption I wrote, and it goes in
our favor.

| Claim | Quality | Basis |
|---|---|---|
| crosvm has a `win_audio` crate specific to Windows | Verified | `win_audio/` in the crosvm repository, BSD-3-Clause license |
| The backend is Windows Core Audio, not CRAS/ALSA | Verified | `win_audio_impl/mod.rs` uses `IMMDeviceEnumerator`, `IAudioClient`, `IAudioRenderClient` |
| Audio capture is implemented too | Verified | `WinAudioCapturer`, `IAudioCaptureClient`, `CaptureResamplerBuffer` |
| A separate audio daemon is needed on Windows | Wrong: it is not needed | everything runs inside the crosvm process |
| Capture is not supported yet | Wrong: it is supported, including the resampler | the code above |

What changed: Windows audio is no longer a risk. What was expected to "maybe need its own
audio server" is already done upstream. The consequences:

- The research item "is there a Windows audio server" is closed, not moved to M4.
- Audio can enter M1 on both OSes; no audio backend work needs to be written.
- A new, smaller but real risk: `win_audio/build.rs` downloads prebuilt DLLs
  (`r8Brain.dll`, `ucrtbased.dll`, `vcruntime140d.dll`) during the build. This means the
  Windows build needs network access and a pinned prebuilt version, and the release package
  has to carry those DLLs. The r8brain license must go into the §9.1 license matrix before
  M5 distribution.

## 5. What is input-to-frame latency on Windows?

Answer: not known yet. The 25-60 ms range is a hypothesis, not a measurement.

| Claim | Quality | Basis |
|---|---|---|
| There is no public benchmark for crosvm + WHPX + Android | Verified (negative) | none found |
| gfxstream avoids the video encode/decode penalty | Verified | gfxstream architecture: GPU commands are forwarded, not video frames |
| Latency is dominated by SurfaceFlinger ↔ DWM synchronization | Estimate | architectural inference |
| 25-60 ms at 60 Hz | Estimate | no measurement |
| 80-150 ms with software rendering | Estimate | no measurement |

What changed: no decision, but the measurement methodology is fixed now so the numbers cannot
be "adjusted" once they are visible:

- Measure in M0 with probe P4 (guest write timestamp vs host present), not with a stopwatch.
- Report three numbers, not one: p50, p95, and max over 1000 events.
- Compare against a reference measured the same way: `adb shell input tap` on the official
  emulator on the same machine. Without a reference, an absolute number means nothing.
- Software rendering is reported separately and is never used to claim readiness.

## Summary of document changes

| Document | Change |
|---|---|
| Design document §7.1 | table replaced with closure status and evidence quality |
| Design document §5.3 (Audio) | note that Windows uses Core Audio inside crosvm |
| Design document §9.1 | r8brain added to the license list to audit |
| CHANGELOG | Unreleased entry |
