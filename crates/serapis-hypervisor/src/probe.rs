//! Classifying GPU path failures.
//!
//! "gfxstream does not work" is a diagnosis nobody can act on. The four failures below have
//! different repair costs and have to be told apart before the M0 decision is made (open
//! question closure research §1).
//!
//! This module only reads evidence that was already collected; it runs nothing.

use std::fmt;

/// The possible outcome of one launch attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hypothesis {
    /// A: the rutabaga/gfxstream context fails to be created before the guest boots.
    ContextInit,
    /// B: the context is created, but the shared memory mapping fails.
    SharedMemory,
    /// C: the guest renders normally and `screencap` is correct, but the host window is blank.
    Present,
    /// D: everything works, the fps is too low to use.
    Performance,
    /// No GPU failure was detected.
    Ok,
    /// The guest failed to boot with no GPU trace. Not this module's concern.
    NotGpu,
}

impl Hypothesis {
    pub fn as_str(self) -> &'static str {
        match self {
            Hypothesis::ContextInit => "A-context",
            Hypothesis::SharedMemory => "B-shared-memory",
            Hypothesis::Present => "C-present",
            Hypothesis::Performance => "D-performance",
            Hypothesis::Ok => "pass",
            Hypothesis::NotGpu => "not-gpu",
        }
    }

    /// The next action. Deliberately one sentence, not a list.
    pub fn advice(self) -> &'static str {
        match self {
            Hypothesis::ContextInit => {
                "Check the rutabaga feature in the crosvm build; if the context cannot be created on WHPX, run the M0 kill criterion."
            }
            Hypothesis::SharedMemory => {
                "The failure is in the memory mapping, not in graphics. Test with --shared-dir disabled and less memory."
            }
            Hypothesis::Present => {
                "The guest is fine. Fix the present path to the host window; do not touch the guest."
            }
            Hypothesis::Performance => {
                "Functionally passing. Record p50/p95 fps, then decide whether Windows stays a v1 target."
            }
            Hypothesis::Ok => "Continue to the input-to-frame latency measurement.",
            Hypothesis::NotGpu => {
                "Read serial.log: the failure is before the GPU. Fix the boot first, and conclude nothing about gfxstream."
            }
        }
    }
}

impl fmt::Display for Hypothesis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The evidence from one attempt. Every field is required; a default value means "not
/// measured" and has to be told apart from "measured, the result is zero".
#[derive(Debug, Clone, Default)]
pub struct Evidence<'a> {
    /// The crosvm log contents, as they are.
    pub log: &'a str,
    /// `sys.boot_completed` appeared on the event channel.
    pub guest_booted: bool,
    /// `screencap` produced an image that is not entirely black.
    pub screenshot_nonblank: bool,
    /// The number of frames that actually reached the host window.
    pub window_frames: u32,
    /// The measured fps on the reference GLES app, when available.
    pub fps: Option<f32>,
}

impl Evidence<'_> {
    /// Threshold D. One number, in one place, so it cannot be adjusted after the number
    /// is seen.
    pub const MIN_USABLE_FPS: f32 = 15.0;
}

/// The verdict together with the log lines behind it. The lines are kept so the verdict
/// can be checked again without running the VM once more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub hypothesis: Hypothesis,
    pub evidence: Vec<String>,
}

impl Verdict {
    pub fn is_pass(&self) -> bool {
        self.hypothesis == Hypothesis::Ok
    }
}

/// The order of the checks is part of the contract: an earlier failure hides a later one.
/// A failed context must not be reported as a present problem.
pub fn assess(evidence: &Evidence<'_>) -> Verdict {
    if !evidence.guest_booted {
        if let Some(line) = first_error_line(evidence.log, &CONTEXT_MARKERS) {
            return Verdict {
                hypothesis: Hypothesis::ContextInit,
                evidence: vec![line],
            };
        }
        if let Some(line) = first_error_line(evidence.log, &MAPPING_MARKERS) {
            return Verdict {
                hypothesis: Hypothesis::SharedMemory,
                evidence: vec![line],
            };
        }
        return Verdict {
            hypothesis: Hypothesis::NotGpu,
            evidence: vec!["the guest did not boot and there is no GPU failure trace".to_owned()],
        };
    }

    if !evidence.screenshot_nonblank {
        return Verdict {
            hypothesis: Hypothesis::NotGpu,
            evidence: vec!["the guest booted but the guest screen is blank".to_owned()],
        };
    }

    if evidence.window_frames == 0 {
        return Verdict {
            hypothesis: Hypothesis::Present,
            evidence: vec!["screencap is nonblank, the host window received 0 frames".to_owned()],
        };
    }

    match evidence.fps {
        Some(fps) if fps < Evidence::MIN_USABLE_FPS => Verdict {
            hypothesis: Hypothesis::Performance,
            evidence: vec![format!("fps {fps:.1} < {:.1}", Evidence::MIN_USABLE_FPS)],
        },
        _ => Verdict {
            hypothesis: Hypothesis::Ok,
            evidence: vec![format!(
                "{} frames reached the window",
                evidence.window_frames
            )],
        },
    }
}

/// Whether the guest log really shows Android finishing its boot.
///
/// Used by `serapis-m0 assess` to reject a `--booted` claim that the given file does not
/// support. The bare word "boot" is not enough: even a failed log mentions booting.
pub fn log_shows_boot(log: &str) -> bool {
    let lower = log.to_ascii_lowercase();
    const MARKERS: [&str; 3] = ["sys.boot_completed", "boot_completed=1", "surfaceflinger"];
    MARKERS.iter().any(|marker| lower.contains(marker))
}

/// Words that mark a GPU context being created or failing to be created.
const CONTEXT_MARKERS: [&str; 4] = ["rutabaga", "gfxstream", "gpu context", "virglrenderer"];
/// Words that mark a memory mapping, not a context creation.
const MAPPING_MARKERS: [&str; 5] = [
    "failed to map",
    "mmap",
    "shared memory",
    "dma-buf",
    "dmabuf",
];

/// The first line that contains a marker **and** a failure word. A marker alone is not
/// enough: a successful log mentions rutabaga too.
fn first_error_line(log: &str, markers: &[&str]) -> Option<String> {
    log.lines()
        .map(str::trim)
        .find(|line| {
            let lower = line.to_ascii_lowercase();
            let flagged = markers.iter().any(|marker| lower.contains(marker));
            let failed = ["fail", "error", "panic", "unable", "denied"]
                .iter()
                .any(|word| lower.contains(word));
            flagged && failed
        })
        .map(str::to_owned)
}
