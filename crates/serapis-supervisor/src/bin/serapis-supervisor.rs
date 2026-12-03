//! The supervisor binary: spawn crosvm, connect the two-way consoles, run the loop.
//!
//! The two-way channel is the mechanism measured in M0: crosvm opens `path` for guest output
//! and `input` for host input, so a pair of FIFOs makes `hvc3` readable and writable. `hvc4`
//! is one-way, guest to host.
//!
//! The guest agent that answers the handshake is Task 7. Until it exists, a real run ends with
//! `BootTimeout`, which still proves the process and the transport are wired.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::task::{Context, Poll};
use std::time::{SystemTime, UNIX_EPOCH};

use serapis_hypervisor::{Backend, ConsolePort, GpuMode, LaunchSpec, NetMode};
use serapis_supervisor::process;
use serapis_supervisor::run::{RunConfig, run};
use serapis_vmm_control::{ControlError, VmmControl};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// The binary never receives an idle or wake request yet, so the guest control is unused.
struct NoopControl;

impl VmmControl for NoopControl {
    fn pause(&self) -> Result<(), ControlError> {
        Ok(())
    }

    fn resume(&self) -> Result<(), ControlError> {
        Ok(())
    }

    fn inflate(&self, _bytes: u64) -> Result<(), ControlError> {
        Ok(())
    }
}

/// Reads from one FIFO and writes to another, so one stream serves the RPC channel.
struct Split<R, W> {
    read: R,
    write: W,
}

impl<R: AsyncRead + Unpin, W: Unpin> AsyncRead for Split<R, W> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.read).poll_read(cx, buf)
    }
}

impl<R: Unpin, W: AsyncWrite + Unpin> AsyncWrite for Split<R, W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.write).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.write).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.write).poll_shutdown(cx)
    }
}

struct Args {
    crosvm: PathBuf,
    root: PathBuf,
    kernel: PathBuf,
    initrd: PathBuf,
    disk: PathBuf,
    memory_mb: u32,
    profile: String,
    token: u64,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let mut crosvm = None;
        let mut root = None;
        let mut kernel = None;
        let mut initrd = None;
        let mut disk = None;
        let mut memory_mb = 2048;
        let mut profile = "phone".to_owned();
        let mut token = None;

        let mut args = std::env::args().skip(1);
        while let Some(flag) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
            match flag.as_str() {
                "--crosvm" => crosvm = Some(PathBuf::from(value()?)),
                "--root" => root = Some(PathBuf::from(value()?)),
                "--kernel" => kernel = Some(PathBuf::from(value()?)),
                "--initrd" => initrd = Some(PathBuf::from(value()?)),
                "--disk" => disk = Some(PathBuf::from(value()?)),
                "--mem" => {
                    memory_mb = value()?
                        .parse()
                        .map_err(|_| "--mem needs a number".to_owned())?;
                }
                "--profile" => profile = value()?,
                "--token" => {
                    token = Some(
                        value()?
                            .parse()
                            .map_err(|_| "--token needs a number".to_owned())?,
                    );
                }
                other => return Err(format!("unknown option: {other}")),
            }
        }

        Ok(Self {
            crosvm: crosvm.ok_or("--crosvm is required")?,
            root: root.ok_or("--root is required")?,
            kernel: kernel.ok_or("--kernel is required")?,
            initrd: initrd.ok_or("--initrd is required")?,
            disk: disk.ok_or("--disk is required")?,
            memory_mb,
            profile,
            token: token.unwrap_or_else(default_token),
        })
    }
}

fn default_token() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0)
}

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("serapis-supervisor: {error}");
            ExitCode::from(1)
        }
    }
}

async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse().map_err(std::io::Error::other)?;
    std::fs::create_dir_all(&args.root)?;

    let rpc_out = args.root.join("hvc3.out");
    let rpc_in = args.root.join("hvc3.in");
    let events_out = args.root.join("hvc4.out");
    for fifo in [&rpc_out, &rpc_in, &events_out] {
        make_fifo(fifo)?;
    }

    let consoles = vec![
        ConsolePort {
            hvc: 0,
            path: args.root.join("hvc0.log"),
            input: None,
        },
        ConsolePort {
            hvc: 1,
            path: args.root.join("hvc1.log"),
            input: None,
        },
        ConsolePort {
            hvc: 2,
            path: args.root.join("hvc2.log"),
            input: None,
        },
        ConsolePort {
            hvc: 3,
            path: rpc_out.clone(),
            input: Some(rpc_in.clone()),
        },
        ConsolePort {
            hvc: 4,
            path: events_out.clone(),
            input: None,
        },
    ];

    let spec = LaunchSpec {
        backend: Backend::Kvm,
        kernel: args.kernel.clone(),
        initrd: args.initrd.clone(),
        disk: args.disk.clone(),
        control_socket: args.root.join("crosvm.sock"),
        serial: args.root.join("serial.log"),
        consoles,
        kernel_cmdline: format!(
            "console=hvc0 androidboot.serapis_profile={} androidboot.serapis_gpu_mode=none",
            args.profile
        ),
        memory_mb: args.memory_mb,
        vcpus: 4,
        gpu: GpuMode::None,
        shared_dir: None,
        net: NetMode::Slirp,
    };

    let violations = spec.validate();
    if !violations.is_empty() {
        return Err(std::io::Error::other(format!("invalid launch spec: {violations:?}")).into());
    }

    // O_RDWR on a FIFO never blocks, and it makes crosvm's own open succeed even before we
    // reach the other side.
    let rpc_read = open_fifo(&rpc_out).await?;
    let rpc_write = open_fifo(&rpc_in).await?;
    let events = open_fifo(&events_out).await?;

    let mut child = process::command(&spec, &args.crosvm).spawn()?;
    println!("crosvm pid {}", child.id());

    let mut rpc = Split {
        read: rpc_read,
        write: rpc_write,
    };
    let outcome = run(&mut rpc, events, NoopControl, RunConfig::new(args.token)).await;

    // SIGKILL leaves a journal to replay; the control socket is the clean stop, and it arrives
    // with the shell (Task 10).
    let _ = child.kill();
    let _ = child.wait();

    match outcome {
        Ok(outcome) => {
            println!("outcome: {outcome:?}");
            Ok(())
        }
        Err(error) => Err(Box::new(error)),
    }
}

fn make_fifo(path: &Path) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let status = std::process::Command::new("mkfifo").arg(path).status()?;
    if !status.success() {
        return Err(std::io::Error::other(format!(
            "mkfifo failed for {}",
            path.display()
        )));
    }
    Ok(())
}

async fn open_fifo(path: &Path) -> std::io::Result<tokio::fs::File> {
    tokio::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .await
}
