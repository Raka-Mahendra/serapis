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
  vm-test  run the CLI acceptance steps against a booted VM (needs a KVM host)
  help   print this message";

fn main() -> ExitCode {
    let task = env::args().nth(1).unwrap_or_else(|| "help".to_owned());
    match task.as_str() {
        "docs" => run_docs(),
        "fmt" => exit(run("cargo", &["fmt", "--all"])),
        "ci" => run_ci(),
        "vm-test" => run_vm_test(),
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
        // A gate maps any failure to 1; `code as u8` would truncate a status such as 256 to 0.
        ExitCode::FAILURE
    }
}

fn run_docs() -> ExitCode {
    exit(python_module("tools.check_docs"))
}

/// Runs a Python module from the repository root, trying `python` then `python3`.
///
/// Returns the module exit code, or `3` when no interpreter is found.
fn python_module(module: &str) -> i32 {
    // Windows installs `python`; many Linux distributions only have `python3`. `python` may be a
    // Python 2 interpreter that cannot import these modules, so remember its failure and give
    // `python3` a chance before returning.
    let mut first_failure: Option<i32> = None;
    for candidate in ["python", "python3"] {
        let status = Command::new(candidate)
            .args(["-m", module])
            .current_dir(root())
            .status();

        match status {
            Ok(status) if status.success() => return 0,
            Ok(status) => {
                if first_failure.is_none() {
                    first_failure = Some(status.code().unwrap_or(1));
                }
            }
            Err(_) => continue,
        }
    }

    if let Some(code) = first_failure {
        return code;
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
            return ExitCode::FAILURE;
        }
    }
    for module in ["tools.check_docs", "tools.i18n_audit"] {
        let code = python_module(module);
        if code != 0 {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// The L3 acceptance steps of Task 13. It needs a booted VM and the `serapis-cli` binary;
/// it runs each CLI command with `--json` and writes the output into `run/evidence/`.
fn run_vm_test() -> ExitCode {
    let evidence = root().join("run").join("evidence");
    if let Err(error) = std::fs::create_dir_all(&evidence) {
        eprintln!("cannot create {}: {error}", evidence.display());
        return ExitCode::from(3);
    }

    let steps: [(&str, &[&str]); 4] = [
        ("init.json", &["init", "--json"]),
        ("session-start.json", &["session", "start", "--json"]),
        (
            "app-launch.json",
            &["app", "launch", "org.example", "--json"],
        ),
        (
            "app-shot.json",
            &[
                "app",
                "shot",
                "org.example",
                "--json",
                "--output",
                "run/evidence/shot.png",
            ],
        ),
    ];

    for (file, args) in steps {
        println!("$ serapis {}", args.join(" "));
        let output = match Command::new("cargo")
            .args(["run", "--quiet", "-p", "serapis-cli", "--"])
            .args(args)
            .current_dir(root())
            .output()
        {
            Ok(output) => output,
            Err(error) => {
                eprintln!("failed to run serapis {}: {error}", args.join(" "));
                return ExitCode::from(3);
            }
        };

        // Write the output even on failure, so the evidence shows what went wrong.
        if let Err(error) = std::fs::write(evidence.join(file), &output.stdout) {
            eprintln!("cannot write {file}: {error}");
            return ExitCode::from(3);
        }
        if !output.status.success() {
            eprintln!("serapis {} exited with {}", args.join(" "), output.status);
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
            return ExitCode::from(1);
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
