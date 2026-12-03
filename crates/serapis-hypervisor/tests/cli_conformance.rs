//! An argv conformance test against the actual pinned crosvm binary.
//!
//! Unlike `spec.rs`, which tests the shape of the argv, this test runs the binary and
//! makes sure the argv is **accepted by the parser**. A failure after parsing (empty
//! kernel, dead hypervisor) is not treated as a test failure.
//!
//! Run by hand:
//!
//! ```text
//! SERAPIS_CROSVM_BIN=C:\src\crosvm\target\debug\crosvm.exe \
//!   cargo test -p serapis-hypervisor --test cli_conformance -- --ignored
//! ```

use std::path::PathBuf;
use std::process::Command;

use serapis_hypervisor::{Backend, LaunchSpec};

fn binary() -> PathBuf {
    std::env::var_os("SERAPIS_CROSVM_BIN")
        .map(PathBuf::from)
        .expect("set SERAPIS_CROSVM_BIN to the crosvm binary at pin 80376d9")
}

fn scratch() -> PathBuf {
    let root = std::env::temp_dir().join("serapis-cli-conformance");
    std::fs::create_dir_all(&root).expect("create the temporary directory");
    std::fs::write(root.join("kernel"), b"x").expect("kernel dummy");
    std::fs::write(root.join("initramfs.img"), b"x").expect("initrd dummy");
    root
}

fn output_of(args: impl IntoIterator<Item = std::ffi::OsString>) -> String {
    let out = Command::new(binary())
        .args(args)
        .output()
        .expect("run crosvm");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
#[ignore = "needs SERAPIS_CROSVM_BIN pointing at the crosvm binary at pin 80376d9"]
fn generated_argv_is_accepted_by_the_pinned_binary() {
    let spec = LaunchSpec::headless_m0(Backend::Whpx, &scratch(), 3072, "phone");

    let text = output_of(spec.argv());
    assert!(
        !text.contains("arg parsing failed"),
        "the parser rejected the argv:\n{text}"
    );
}

#[test]
#[cfg(windows)]
#[ignore = "needs SERAPIS_CROSVM_BIN pointing at the crosvm binary at pin 80376d9"]
fn the_same_test_detects_a_flag_windows_does_not_have() {
    // Negative control: proves the test above can fail. `--shared-dir` is
    // cfg(android/linux) and the Windows parser accepts it as an unknown argument.
    let spec = LaunchSpec::headless_m0(Backend::Whpx, &scratch(), 3072, "phone");
    let mut argv: Vec<std::ffi::OsString> = spec.argv();
    let kernel = argv.pop().expect("positional kernel");
    argv.push("--shared-dir".into());
    argv.push("C:\\does-not-exist".into());
    argv.push(kernel);

    let text = output_of(argv);
    assert!(
        text.contains("arg parsing failed"),
        "the negative control did not catch the missing flag:\n{text}"
    );
}
