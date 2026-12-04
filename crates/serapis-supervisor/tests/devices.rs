//! Device arguments the supervisor hands to crosvm.
//!
//! `process::command` is what the supervisor actually spawns, so these tests cover the path
//! from a [`LaunchSpec`] to the crosvm argv, not `LaunchSpec` alone.

use std::path::{Path, PathBuf};

use serapis_hypervisor::{AudioMode, Backend, LaunchSpec};
use serapis_supervisor::process::command;

fn spec() -> LaunchSpec {
    LaunchSpec::headless_m0(Backend::Kvm, Path::new("/tmp/run"), 3072, "phone")
}

fn args(spec: &LaunchSpec) -> Vec<String> {
    command(spec, Path::new("/usr/bin/crosvm"))
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

fn value_after(argv: &[String], flag: &str) -> Option<String> {
    let index = argv.iter().position(|arg| arg == flag)?;
    argv.get(index + 1).cloned()
}

#[test]
fn the_null_audio_sink_reaches_the_crosvm_command() {
    let argv = args(&spec().audio(AudioMode::Null));
    assert_eq!(
        value_after(&argv, "--virtio-snd").as_deref(),
        Some("backend=null")
    );
}

#[test]
fn a_shared_directory_reaches_the_crosvm_command() {
    let mut spec = spec();
    spec.shared_dir = Some(PathBuf::from("/tmp/host"));
    let argv = args(&spec);
    assert_eq!(
        value_after(&argv, "--shared-dir").as_deref(),
        Some("/tmp/host:shared:type=fs")
    );
}

#[test]
fn no_device_flags_are_sent_without_configuration() {
    let argv = args(&spec());
    assert!(!argv.iter().any(|arg| arg == "--virtio-snd"), "{argv:?}");
    assert!(!argv.iter().any(|arg| arg == "--shared-dir"), "{argv:?}");
}
