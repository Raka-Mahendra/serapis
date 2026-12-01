//! Kontrak `LaunchSpec` terhadap CLI crosvm yang benar-benar terpasang.
//!
//! Setiap nama flag di sini berasal dari `crosvm run --help` pada pin
//! `80376d9` (lihat `docs/reference/crosvm-flags.md`), bukan dari ingatan.

use std::path::{Path, PathBuf};

use serapis_hypervisor::{
    Backend, GpuMode, HVC_EVENT, HVC_KERNEL_LOG, LaunchSpec, NetMode, Violation,
};

fn spec() -> LaunchSpec {
    LaunchSpec::headless_m0(Backend::Kvm, Path::new("/tmp/run"), 3072, "phone")
}

/// Nilai setelah setiap `--serial`, berurutan.
fn serial_values(argv: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for (index, arg) in argv.iter().enumerate() {
        if arg == "--serial" {
            out.push(argv[index + 1].clone());
        }
    }
    out
}

fn value_after<'a>(argv: &'a [String], flag: &str) -> Option<&'a String> {
    let index = argv.iter().position(|arg| arg == flag)?;
    argv.get(index + 1)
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
fn kernel_is_the_trailing_positional_argument() {
    let spec = spec();
    let argv = spec.argv_display();

    assert_eq!(argv[0], "run");
    assert!(!argv.iter().any(|arg| arg == "--kernel"));
    assert_eq!(
        argv.last(),
        Some(&spec.kernel.to_string_lossy().into_owned()),
        "kernel harus menjadi argumen posisional terakhir: {argv:?}"
    );
}

#[test]
fn all_five_console_ports_are_emitted_in_number_order() {
    let mut spec = spec();
    spec.consoles.reverse();

    let argv = spec.argv_display();
    let values = serial_values(&argv);
    assert_eq!(
        values.len(),
        6,
        "5 virtio-console + 1 serial mentah: {values:?}"
    );

    let consoles: Vec<&String> = values
        .iter()
        .filter(|value| value.contains("hardware=virtio-console"))
        .collect();
    assert_eq!(consoles.len(), 5, "{values:?}");

    // `num` 1-based di crosvm; guest melihatnya sebagai `hvc{num-1}`.
    for (index, value) in consoles.iter().enumerate() {
        let expected = format!("num={},name=hvc{}", index + 1, index);
        assert!(value.contains(&expected), "{value} tidak memuat {expected}");
    }
    assert!(consoles[0].contains("type=file"), "{:?}", consoles[0]);
    assert!(consoles[0].contains("path="), "{:?}", consoles[0]);
}

#[test]
fn raw_serial_log_uses_the_8250_backend() {
    let spec = spec();
    let argv = spec.argv_display();

    let raw = serial_values(&argv)
        .into_iter()
        .find(|value| value.contains("hardware=serial"))
        .expect("ada satu serial mentah");
    assert!(raw.contains("type=file"), "{raw}");
    assert!(
        raw.contains(&spec.serial.to_string_lossy().into_owned()),
        "{raw}"
    );
}

#[test]
fn block_device_uses_block_not_the_deprecated_disk_flag() {
    let spec = spec();
    let argv = spec.argv_display();

    assert!(!argv.iter().any(|arg| arg == "--disk"));
    assert!(!argv.iter().any(|arg| arg == "--rwdisk"));
    let block = value_after(&argv, "--block").expect("--block ada");
    assert_eq!(block, &format!("path={}", spec.disk.display()));
}

#[test]
fn memory_and_cpu_count_use_key_value_form() {
    let spec = spec();
    let argv = spec.argv_display();

    assert_eq!(
        value_after(&argv, "--mem").map(String::as_str),
        Some("size=3072")
    );
    assert_eq!(
        value_after(&argv, "--cpus").map(String::as_str),
        Some("num-cores=4")
    );
}

#[test]
fn gpu_host_asks_for_gfxstream_and_none_asks_for_nothing() {
    let mut accel = spec();
    accel.gpu = GpuMode::Host;
    let argv = accel.argv_display();
    assert_eq!(
        value_after(&argv, "--gpu").map(String::as_str),
        Some("backend=gfxstream"),
        "nilai telanjang ditolak crosvm: {argv:?}"
    );

    let mut guest = spec();
    guest.gpu = GpuMode::Guest;
    assert_eq!(
        value_after(&guest.argv_display(), "--gpu").map(String::as_str),
        Some("backend=2d")
    );

    let headless = spec();
    assert!(!headless.argv_display().iter().any(|arg| arg == "--gpu"));
}

#[test]
fn argv_never_emits_net_because_crosvm_needs_a_tap() {
    // `crosvm run --net` hanya menerima tap-name/tap-fd/host-ip. `slirp` bukan
    // nilai yang sah dan flag ini tidak ada di build Windows.
    for mode in [NetMode::Slirp, NetMode::None] {
        let mut spec = spec();
        spec.net = mode;
        assert!(
            !spec.argv_display().iter().any(|arg| arg == "--net"),
            "mode {mode:?} tidak boleh memaksa flag jaringan: {:?}",
            spec.argv_display()
        );
    }
}

#[test]
fn shared_dir_is_emitted_on_kvm_and_rejected_on_whpx() {
    let mut kvm = spec();
    kvm.shared_dir = Some(PathBuf::from("/tmp/run/emulated/0"));
    assert!(kvm.validate().is_empty(), "{:?}", kvm.validate());
    assert_eq!(
        value_after(&kvm.argv_display(), "--shared-dir").map(String::as_str),
        Some("/tmp/run/emulated/0")
    );

    let mut whpx = LaunchSpec::headless_m0(Backend::Whpx, Path::new(r"C:\run"), 3072, "phone");
    whpx.shared_dir = Some(PathBuf::from(r"C:\run\emulated"));
    assert!(
        whpx.validate().contains(&Violation::SharedDirNeedsUnix),
        "{:?}",
        whpx.validate()
    );
    assert!(
        !whpx.argv_display().iter().any(|arg| arg == "--shared-dir"),
        "jangan kirim flag yang tidak dikenal binary Windows"
    );
}

#[test]
fn whpx_is_not_the_upstream_tested_backend() {
    assert!(Backend::Kvm.upstream_tested());
    assert!(!Backend::Whpx.upstream_tested());
    assert_eq!(Backend::from_name("whpx"), Some(Backend::Whpx));
    assert_eq!(Backend::from_name("hyperv"), None);
}

#[test]
fn a_path_that_cannot_be_embedded_in_a_key_value_list_is_rejected() {
    let mut spec = spec();
    let port = spec
        .consoles
        .iter_mut()
        .find(|port| port.hvc == HVC_KERNEL_LOG)
        .expect("kanal 0 ada");
    port.path = PathBuf::from("/tmp/run/hvc,0.log");

    assert_eq!(spec.validate(), vec![Violation::PathNotEncodable]);
}

#[test]
fn duplicate_channel_is_reported() {
    let mut spec = spec();
    spec.consoles.push(spec.consoles[0].clone());

    assert!(
        spec.validate()
            .contains(&Violation::DuplicateChannel(HVC_KERNEL_LOG))
    );
}

#[test]
fn every_required_channel_must_be_present() {
    let mut spec = spec();
    spec.consoles.retain(|port| port.hvc != HVC_EVENT);

    assert!(
        spec.validate()
            .contains(&Violation::MissingChannel(HVC_EVENT)),
        "{:?}",
        spec.validate()
    );
}

#[test]
fn memory_below_android_minimum_is_rejected() {
    let mut spec = spec();
    spec.memory_mb = 512;

    assert_eq!(spec.validate(), vec![Violation::MemoryTooLow(512)]);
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
