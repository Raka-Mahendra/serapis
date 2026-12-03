use std::process::ExitCode;

use clap::Parser;
use serapis_cli::cli::Cli;
use serapis_cli::exit::Exit;

fn main() -> ExitCode {
    // `--help` and `--version` are handled by clap, which exits before this returns.
    let _cli = Cli::parse();

    // Command execution arrives with the supervisor and the shell. Until then the binary
    // reports that the surface is parsed, instead of pretending a command ran.
    eprintln!("not implemented: command execution follows with the supervisor");
    ExitCode::from(Exit::General.code())
}
