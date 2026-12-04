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

/// Raw bytes per install chunk. The base64 frame must stay under the 1 MiB cap.
pub const INSTALL_CHUNK: usize = 512 * 1024;

pub fn install_begin_request(id: u64, name: &str, size: usize, reinstall: bool) -> Request {
    Request {
        id,
        method: Method::InstallPackage,
        params: serde_json::json!({
            "mode": "begin",
            "name": name,
            "size": size,
            "reinstall": reinstall,
        })
        .to_string(),
        deadline_ms: TIMEOUT_MS,
    }
}

pub fn install_chunk_request(id: u64, chunk: &[u8]) -> Request {
    Request {
        id,
        method: Method::InstallPackage,
        params: serde_json::json!({
            "mode": "chunk",
            "data": base64::engine::general_purpose::STANDARD.encode(chunk),
        })
        .to_string(),
        deadline_ms: TIMEOUT_MS,
    }
}

pub fn install_commit_request(id: u64) -> Request {
    Request {
        id,
        method: Method::InstallPackage,
        params: serde_json::json!({ "mode": "commit" }).to_string(),
        deadline_ms: 30_000,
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
        Command::App {
            command: AppCommand::Install { apk, reinstall },
        } => run_install(&path, apk, *reinstall, cli.json),
        other => Err(format!("not implemented: {other:?}")),
    }
}

fn run_install(
    control: &std::path::Path,
    apk: &std::path::Path,
    reinstall: bool,
    json: bool,
) -> Result<(), String> {
    let bytes =
        std::fs::read(apk).map_err(|error| format!("cannot read {}: {error}", apk.display()))?;
    let name = apk
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("upload.apk")
        .to_owned();

    call(
        control,
        &install_begin_request(10, &name, bytes.len(), reinstall),
    )
    .map_err(display)?;
    for chunk in bytes.chunks(INSTALL_CHUNK) {
        call(control, &install_chunk_request(11, chunk)).map_err(display)?;
    }
    let response = call(control, &install_commit_request(12)).map_err(display)?;
    let result = payload(&response)?;

    if json {
        println!("{result}");
        return Ok(());
    }
    let value: serde_json::Value =
        serde_json::from_str(result).map_err(|error| format!("invalid install JSON: {error}"))?;
    let output = value
        .get("output")
        .and_then(|value| value.as_str())
        .unwrap_or("ok");
    println!("installed {} ({output})", apk.display());
    Ok(())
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

/// `getScreenshot` returns the base64 PNG in the response `result` string.
pub fn decode_screenshot(response: &Response) -> Result<Vec<u8>, String> {
    let result = payload(response)?;
    base64::engine::general_purpose::STANDARD
        .decode(result)
        .map_err(|error| format!("invalid base64: {error}"))
}
