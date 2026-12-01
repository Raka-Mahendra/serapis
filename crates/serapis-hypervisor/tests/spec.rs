use std::path::Path;

use serapis_hypervisor::{
    Backend, ConsolePort, GpuMode, HVC_EVENT, HVC_KERNEL_LOG, LaunchSpec, NetMode, Violation,
};

fn spec() -> LaunchSpec {
    LaunchSpec::headless_m0(Backend::Kvm, Path::new("/tmp/run"), 3072, "phone")
}

#[test]
fn headless_plan_is_valid_and_has_no_vsock() {
    let spec = spec();
    assert!(spec.validate().is_empty(), "{:?}", spec.validate());

    let argv = spec.argv_display();
    assert!(
        !argv.iter().any(|arg| arg.contains("vsock")),
        "vsock tidak boleh ada di jalur wajib: {argv:?}"
    );
}

#[test]
fn all_five_console_ports_are_emitted_in_order() {
    let mut spec = spec();
    spec.consoles.reverse();

    let argv = spec.argv_display();
    let flags = argv.iter().filter(|arg| *arg == "--virtio-console").count();
    assert_eq!(flags, 5, "{argv:?}");

    let mut paths = Vec::new();
    for (index, arg) in argv.iter().enumerate() {
        if arg == "--virtio-console" {
            paths.push(argv[index + 1].clone());
        }
    }
    assert!(paths[0].ends_with("hvc0.log"), "{paths:?}");
    assert!(paths[4].ends_with("hvc4.log"), "{paths:?}");
}

#[test]
fn missing_channel_is_rejected_before_the_vm_starts() {
    let mut spec = spec();
    spec.consoles.retain(|port| port.hvc != HVC_EVENT);

    assert_eq!(spec.validate(), vec![Violation::MissingChannel(HVC_EVENT)]);
}

#[test]
fn duplicate_channel_is_rejected() {
    let mut spec = spec();
    spec.consoles.push(ConsolePort {
        hvc: HVC_KERNEL_LOG,
        path: "/tmp/duplicate.log".into(),
    });

    assert!(
        spec.validate()
            .contains(&Violation::DuplicateChannel(HVC_KERNEL_LOG))
    );
}

#[test]
fn memory_below_android_minimum_is_rejected() {
    let mut spec = spec();
    spec.memory_mb = 512;

    assert_eq!(spec.validate(), vec![Violation::MemoryTooLow(512)]);
}

#[test]
fn gpu_host_asks_for_gfxstream_and_none_asks_for_nothing() {
    let mut accel = spec();
    accel.gpu = GpuMode::Host;
    let argv = accel.argv_display();
    let index = argv
        .iter()
        .position(|arg| arg == "--gpu")
        .expect("--gpu ada");
    assert_eq!(argv[index + 1], "gfxstream");

    let headless = spec();
    assert!(!headless.argv_display().iter().any(|arg| arg == "--gpu"));
}

#[test]
fn slirp_is_the_only_network_mode_that_emits_a_flag() {
    let mut spec = spec();
    spec.net = NetMode::None;
    assert!(!spec.argv_display().iter().any(|arg| arg == "--net"));
}

#[test]
fn kernel_cmdline_carries_the_profile_contract() {
    let spec = spec();
    let cmdline = &spec.kernel_cmdline;

    assert!(cmdline.contains(&format!("console=hvc{HVC_KERNEL_LOG}")));
    assert!(cmdline.contains("androidboot.serapis_profile=phone"));
    assert!(cmdline.contains("androidboot.serapis_gpu_mode=none"));
}

#[test]
fn switching_gpu_mode_rewrites_the_boot_property() {
    let spec = spec().with_gpu(GpuMode::Host);

    assert_eq!(spec.gpu, GpuMode::Host);
    assert!(
        spec.kernel_cmdline
            .contains("androidboot.serapis_gpu_mode=host")
    );
    assert!(!spec.kernel_cmdline.contains("gpu_mode=none"));
    assert_eq!(spec.validate(), Vec::new());
}

#[test]
fn backend_reports_whether_upstream_tests_it() {
    assert!(Backend::Kvm.upstream_tested());
    assert!(!Backend::Whpx.upstream_tested());
    assert_eq!(Backend::from_name("whpx"), Some(Backend::Whpx));
    assert_eq!(Backend::from_name("hyperv"), None);
}
