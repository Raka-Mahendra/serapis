use serapis_hypervisor::probe::{Evidence, Hypothesis, assess};

fn evidence<'a>(log: &'a str) -> Evidence<'a> {
    Evidence {
        log,
        ..Evidence::default()
    }
}

#[test]
fn a_context_failure_is_not_reported_as_a_present_failure() {
    let e = evidence("crosvm: error: failed to create rutabaga context\nbooting linux\n");

    let verdict = assess(&e);
    assert_eq!(verdict.hypothesis, Hypothesis::ContextInit);
    assert!(verdict.evidence[0].contains("rutabaga"));
}

#[test]
fn b_mapping_failure_requires_a_booted_guest_to_be_distinguished() {
    let e = evidence("gpu: failed to map shared memory region 0x7f00\n");

    assert_eq!(assess(&e).hypothesis, Hypothesis::SharedMemory);
}

#[test]
fn a_successful_context_log_is_not_a_failure() {
    let e = evidence("rutabaga: context created with gfxstream\nbooting linux\n");

    assert_eq!(assess(&e).hypothesis, Hypothesis::NotGpu);
}

#[test]
fn c_guest_renders_but_window_receives_nothing() {
    let e = Evidence {
        guest_booted: true,
        screenshot_nonblank: true,
        window_frames: 0,
        ..Evidence::default()
    };

    assert_eq!(assess(&e).hypothesis, Hypothesis::Present);
}

#[test]
fn d_functional_but_below_the_fps_floor() {
    let e = Evidence {
        guest_booted: true,
        screenshot_nonblank: true,
        window_frames: 42,
        fps: Some(11.5),
        ..Evidence::default()
    };

    let verdict = assess(&e);
    assert_eq!(verdict.hypothesis, Hypothesis::Performance);
    assert!(verdict.evidence[0].contains("11.5"));
}

#[test]
fn exactly_at_the_floor_passes() {
    let e = Evidence {
        guest_booted: true,
        screenshot_nonblank: true,
        window_frames: 42,
        fps: Some(Evidence::MIN_USABLE_FPS),
        ..Evidence::default()
    };

    assert!(assess(&e).is_pass());
}

#[test]
fn a_boot_failure_without_gpu_evidence_is_not_blamed_on_gfxstream() {
    let e = evidence("kernel panic: not syncing VFS unable to mount root fs\n");

    let verdict = assess(&e);
    assert_eq!(verdict.hypothesis, Hypothesis::NotGpu);
    assert!(verdict.hypothesis.advice().contains("serial.log"));
}

#[test]
fn a_booted_guest_with_a_blank_screen_is_not_a_gpu_verdict() {
    let e = Evidence {
        guest_booted: true,
        ..Evidence::default()
    };

    assert_eq!(assess(&e).hypothesis, Hypothesis::NotGpu);
}
