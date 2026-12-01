//! CLI `serapis-m0 assess` tidak boleh menghasilkan `lulus` dari klaim yang tidak
//! didukung isi log.
//!
//! Kejadian nyata (M0 Tugas 8): `assess --log <log gagal sandbox> --booted --screencap
//! --frames 1` mencetak `hipotesis: lulus` padahal run itu tidak pernah boot dan tidak
//! pernah membuat jendela. Alat dipakai untuk memutuskan gate, jadi klaim yang tidak
//! bisa dibuktikan oleh berkas yang diberikan harus ditolak.

use std::process::Command;

const BOOTED_LOG: &str = "init: starting service 'zygote'
init: starting service 'surfaceflinger'
1
";

/// Log dari run gfxstream yang gagal di sandbox: tidak ada penanda boot sama sekali.
const UNBOOTED_LOG: &str = "crosvm entering multiprocess mode\n\
[EglOsApi_egl.cpp(202)] EglOsGlLibrary: Could not open GL library libGLESv2.so\n\
ERROR crosvm] exiting with error 1: the architecture failed to build the vm\n";

fn assess(log: &str, extra: &[&str]) -> (i32, String) {
    let dir = std::env::temp_dir().join(format!("serapis-probe-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    // Nama berkas unik per panggilan: test berjalan paralel dalam satu proses.
    let tag: u64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let path = dir.join(format!(
        "crosvm-{tag}-{:?}.log",
        std::thread::current().id()
    ));
    std::fs::write(&path, log).expect("write log");

    let output = Command::new(env!("CARGO_BIN_EXE_serapis-m0"))
        .args(["assess", "--log"])
        .arg(&path)
        .args(extra)
        .output()
        .expect("run serapis-m0");

    // Test yang sama berjalan paralel; jangan hapus berkas milik test lain.
    let _ = std::fs::remove_file(&path);

    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.code().unwrap_or(-1), text)
}

#[test]
fn a_boot_claim_against_a_log_without_boot_markers_is_rejected() {
    let (code, out) = assess(UNBOOTED_LOG, &["--booted", "--screencap", "--frames", "1"]);

    assert_ne!(code, 0, "klaim --booted tanpa bukti log harus gagal: {out}");
    assert!(
        !out.contains("lulus"),
        "putusan lulus tidak boleh muncul tanpa bukti: {out}"
    );
    assert!(
        out.contains("boot_completed") || out.contains("SurfaceFlinger"),
        "pesan harus menyebut penanda yang dicari: {out}"
    );
}

#[test]
fn a_frame_count_is_rejected_without_a_screencap_claim() {
    let (code, out) = assess(BOOTED_LOG, &["--booted", "--frames", "1"]);

    assert_ne!(code, 0, "--frames tanpa --screencap tidak bermakna: {out}");
}

#[test]
fn a_fully_substantiated_run_still_passes() {
    let (code, out) = assess(BOOTED_LOG, &["--booted", "--screencap", "--frames", "1"]);

    assert_eq!(code, 0, "{out}");
    assert!(out.contains("hipotesis: lulus"), "{out}");
}

#[test]
fn an_honest_non_pass_is_still_reported() {
    let (code, out) = assess(BOOTED_LOG, &["--booted", "--screencap", "--frames", "0"]);

    // Bukan lulus, jadi kode keluar 1 — sama seperti sebelum perbaikan. Yang diuji di
    // sini adalah hipotesisnya tetap dilaporkan, bukan ditolak sebagai input salah.
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("hipotesis: C-present"), "{out}");
}
