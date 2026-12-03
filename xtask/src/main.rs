//! Development tasks that are not worth a separate shell script per OS.
//!
//! `cargo xtask <task>` runs from anywhere inside the repository.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
cargo xtask <task>

  docs   check links, encoding, and line endings across the documentation
  fmt    format the whole workspace
  ci     run the same gate as CI: fmt, clippy, test, docs, language
  help   print this message";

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
            eprintln!("unknown task: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is always inside the workspace")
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
    exit(python_module("tools.check_docs"))
}

/// Runs a Python module from the repository root, trying `python` then `python3`.
///
/// Returns the module exit code, or `3` when no interpreter is found.
fn python_module(module: &str) -> i32 {
    // Windows installs `python`; many Linux distributions only have `python3`.
    for candidate in ["python", "python3"] {
        let status = Command::new(candidate)
            .args(["-m", module])
            .current_dir(root())
            .status();

        match status {
            Ok(status) if status.success() => return 0,
            Ok(status) => return status.code().unwrap_or(1),
            Err(_) => continue,
        }
    }

    eprintln!("python not found; install Python 3 or run `python -m {module}` yourself");
    3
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
    for module in ["tools.check_docs", "tools.i18n_audit"] {
        let code = python_module(module);
        if code != 0 {
            return ExitCode::from(code as u8);
        }
    }
    ExitCode::SUCCESS
}

/// Returns the child process exit code; `0` means pass.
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
            eprintln!("failed to run {program}: {error}");
            3
        }
    }
}
