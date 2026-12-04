//! Turns a parsed command into one RPC call and renders the response.

use std::path::PathBuf;

use base64::Engine;
use serapis_agent_protocol::rpc::{Method, Request, Response};

use crate::cli::{AppCommand, Cli, Command};
use crate::client::call;

const TIMEOUT_MS: u64 = 5_000;
const LAUNCH_TIMEOUT_MS: u64 = 30_000;

pub fn status_request(id: u64) -> Request {
    Request {
        id,
        method: Method::GetStatus,
        params: "{}".to_owned(),
        deadline_ms: TIMEOUT_MS,
    }
}

pub fn launch_request(id: u64, package: &str) -> Request {
    Request {
        id,
        method: Method::LaunchApp,
        params: serde_json::json!({ "package": package }).to_string(),
        deadline_ms: LAUNCH_TIMEOUT_MS,
    }
}

pub fn screenshot_request(id: u64) -> Request {
    Request {
        id,
        method: Method::GetScreenshot,
        params: "{}".to_owned(),
        deadline_ms: TIMEOUT_MS,
    }
}

/// The supervisor control socket. `--control` wins, then `<data-dir>/control.sock`.
pub fn control_path(cli: &Cli) -> PathBuf {
    if let Some(path) = &cli.control {
        return path.clone();
    }
    if let Some(data) = &cli.data_dir {
        return data.join("control.sock");
    }
    default_data_dir().join("control.sock")
}

fn default_data_dir() -> PathBuf {
    #[cfg(unix)]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("serapis");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".local/share/serapis");
        }
        PathBuf::from(".serapis")
    }
    #[cfg(not(unix))]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Serapis");
        }
        PathBuf::from(".serapis")
    }
}

/// Run one command. The error is a message for the user; `main` maps it to an exit code.
pub fn execute(cli: &Cli) -> Result<(), String> {
    let path = control_path(cli);
    match &cli.command {
        Command::Status => {
            let response = call(&path, &status_request(1)).map_err(display)?;
            print_status(&response, cli.json)
        }
        Command::App {
            command: AppCommand::Launch { package, .. },
        } => {
            let response = call(&path, &launch_request(2, package)).map_err(display)?;
            print_ok(&response, &format!("launched {package}"))
        }
        Command::App {
            command: AppCommand::Shot { package, output },
        } => {
            let response = call(&path, &screenshot_request(3)).map_err(display)?;
            let png = decode_screenshot(&response)?;
            std::fs::write(output, &png)
                .map_err(|error| format!("cannot write {}: {error}", output.display()))?;
            println!(
                "saved {} ({} bytes) for {package}",
                output.display(),
                png.len()
            );
            Ok(())
        }
        other => Err(format!("not implemented: {other:?}")),
    }
}

fn display(error: crate::client::ClientError) -> String {
    error.to_string()
}

fn payload(response: &Response) -> Result<&str, String> {
    if !response.ok {
        return Err(response
            .error
            .clone()
            .unwrap_or_else(|| "the agent reported an error".to_owned()));
    }
    response
        .result
        .as_deref()
        .ok_or_else(|| "the agent returned no result".to_owned())
}

fn print_ok(response: &Response, message: &str) -> Result<(), String> {
    payload(response)?;
    println!("{message}");
    Ok(())
}

fn print_status(response: &Response, json: bool) -> Result<(), String> {
    let result = payload(response)?;
    if json {
        println!("{result}");
        return Ok(());
    }
    let value: serde_json::Value =
        serde_json::from_str(result).map_err(|error| format!("invalid status JSON: {error}"))?;
    let state = value
        .get("boot_state")
        .and_then(|value| value.as_str())
        .unwrap_or("unknown");
    let version = value
        .get("agent_version")
        .and_then(|value| value.as_str())
        .unwrap_or("unknown");
    println!("state: {state}");
    println!("agent: {version}");
    Ok(())
}

/// `getScreenshot` returns a JSON string holding base64 PNG bytes.
pub fn decode_screenshot(response: &Response) -> Result<Vec<u8>, String> {
    let result = payload(response)?;
    let encoded: String = serde_json::from_str(result)
        .map_err(|error| format!("screenshot is not a JSON string: {error}"))?;
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| format!("invalid base64: {error}"))
}
