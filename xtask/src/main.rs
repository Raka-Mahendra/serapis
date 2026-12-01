//! Tugas pengembangan yang tidak layak menjadi skrip shell terpisah per OS.
//!
//! `cargo xtask <tugas>` berjalan dari mana saja di dalam repositori.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
cargo xtask <tugas>

  docs   periksa tautan, encoding, dan akhir baris seluruh dokumentasi
  fmt    rapikan format seluruh workspace
  ci     jalankan gerbang yang sama dengan CI: fmt, clippy, test, docs
  help   tampilkan pesan ini";

fn main() -> ExitCode {
    let task = env::args().nth(1).unwrap_or_else(|| "help".to_owned());
    match task.as_str() {
        "docs" => run_docs(),
        "fmt" => exit(run("cargo", &["fmt", "--all"])),
        "ci" => run_ci(),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("tugas tidak dikenal: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask selalu berada di dalam workspace")
        .to_path_buf()
}

fn exit(code: i32) -> ExitCode {
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(code as u8)
    }
}

fn run_docs() -> ExitCode {
    // Windows memasang `python`; banyak distro Linux hanya punya `python3`.
    for candidate in ["python", "python3"] {
        let status = Command::new(candidate)
            .args(["-m", "tools.check_docs"])
            .current_dir(root())
            .status();

        match status {
            Ok(status) if status.success() => return ExitCode::SUCCESS,
            Ok(_) => return ExitCode::FAILURE,
            Err(_) => continue,
        }
    }

    eprintln!("python tidak ditemukan; pasang Python 3 atau jalankan tools/check_docs.py sendiri");
    ExitCode::from(3)
}

fn run_ci() -> ExitCode {
    let steps: [(&str, &[&str]); 3] = [
        ("cargo", &["fmt", "--all", "--check"]),
        (
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        ("cargo", &["test", "--workspace"]),
    ];

    for (program, args) in steps {
        let code = run(program, args);
        if code != 0 {
            return ExitCode::from(code as u8);
        }
    }
    run_docs()
}

/// Mengembalikan kode keluar proses anak; `0` berarti lulus.
fn run(program: &str, args: &[&str]) -> i32 {
    println!("$ {program} {}", args.join(" "));
    match Command::new(program)
        .args(args)
        .current_dir(root())
        .status()
    {
        Ok(status) if status.success() => 0,
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("gagal menjalankan {program}: {error}");
            3
        }
    }
}
