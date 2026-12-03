use std::path::Path;

use serapis_hypervisor::{Backend, LaunchSpec};
use serapis_supervisor::process::{ExitReason, command, spawn_and_wait};

#[cfg(windows)]
fn failing_shell() -> std::process::Command {
    let mut command = std::process::Command::new("cmd");
    command.args(["/C", "exit 3"]);
    command
}

#[cfg(not(windows))]
fn failing_shell() -> std::process::Command {
    let mut command = std::process::Command::new("sh");
    command.args(["-c", "exit 3"]);
    command
}

#[test]
fn a_non_zero_exit_is_reported_as_a_crash_with_its_code() {
    let reason = spawn_and_wait(failing_shell()).unwrap();
    assert_eq!(reason, ExitReason::Crashed(Some(3)));
}

#[test]
fn the_command_matches_the_launch_spec_argv() {
    let spec = LaunchSpec::headless_m0(Backend::Kvm, Path::new("/tmp/run"), 3072, "phone");
    let built = command(&spec, Path::new("/usr/bin/crosvm"));

    assert_eq!(
        built.get_program(),
        Path::new("/usr/bin/crosvm").as_os_str()
    );
    let args: Vec<String> = built
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, spec.argv_display());
}
