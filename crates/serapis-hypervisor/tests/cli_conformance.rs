//! Uji konformitas argv terhadap binary crosvm yang sebenarnya di-pin.
//!
//! Berbeda dari `spec.rs` yang menguji bentuk argv, tes ini menjalankan binary dan
//! memastikan argv **diterima parser**. Kegagalan sesudah parsing (kernel kosong,
//! hypervisor mati) tidak dianggap kegagalan tes.
//!
//! Jalankan manual:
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
        .expect("set SERAPIS_CROSVM_BIN ke binary crosvm pada pin 80376d9")
}

fn scratch() -> PathBuf {
    let root = std::env::temp_dir().join("serapis-cli-conformance");
    std::fs::create_dir_all(&root).expect("buat direktori sementara");
    std::fs::write(root.join("kernel"), b"x").expect("kernel dummy");
    std::fs::write(root.join("initramfs.img"), b"x").expect("initrd dummy");
    root
}

fn output_of(args: impl IntoIterator<Item = std::ffi::OsString>) -> String {
    let out = Command::new(binary())
        .args(args)
        .output()
        .expect("jalankan crosvm");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
#[ignore = "butuh SERAPIS_CROSVM_BIN menunjuk binary crosvm pada pin 80376d9"]
fn generated_argv_is_accepted_by_the_pinned_binary() {
    let spec = LaunchSpec::headless_m0(Backend::Whpx, &scratch(), 3072, "phone");

    let text = output_of(spec.argv());
    assert!(
        !text.contains("arg parsing failed"),
        "argv ditolak parser:\n{text}"
    );
}

#[test]
#[cfg(windows)]
#[ignore = "butuh SERAPIS_CROSVM_BIN menunjuk binary crosvm pada pin 80376d9"]
fn the_same_test_detects_a_flag_windows_does_not_have() {
    // Kontrol negatif: membuktikan tes di atas bisa gagal. `--shared-dir` adalah
    // cfg(android/linux) dan diterima parser Windows sebagai argumen tak dikenal.
    let spec = LaunchSpec::headless_m0(Backend::Whpx, &scratch(), 3072, "phone");
    let mut argv: Vec<std::ffi::OsString> = spec.argv();
    let kernel = argv.pop().expect("kernel posisional");
    argv.push("--shared-dir".into());
    argv.push("C:\\tidak-ada".into());
    argv.push(kernel);

    let text = output_of(argv);
    assert!(
        text.contains("arg parsing failed"),
        "kontrol negatif tidak menangkap flag yang tidak ada:\n{text}"
    );
}
