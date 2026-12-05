use std::process::ExitCode;

use clap::Parser;
use serapis_cli::cli::Cli;
use serapis_cli::commands::execute;
use serapis_cli::exit::Exit;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match execute(&cli) {
        Ok(()) => ExitCode::from(Exit::Ok.code()),
        Err(failure) => {
            eprintln!("{}", failure.message());
            ExitCode::from(failure.exit().code())
        }
    }
}
