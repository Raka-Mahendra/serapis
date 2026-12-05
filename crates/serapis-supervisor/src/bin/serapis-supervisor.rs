//! The supervisor binary: spawn crosvm, connect the console sockets, run the loop.
//!
//! `hvc3` and `hvc4` use Unix stream sockets (`type=unix-stream`). crosvm connects to an
//! existing socket, so the host binds first. `hvc3` adds `input-unix-stream` to make the socket
//! two-way; `hvc4` is one-way, guest to host.
//!
//! The guest agent that answers the handshake is Task 7. Until it exists, a real run ends with
//! `BootTimeout`, which still proves the process and the transport are wired.

#[cfg(unix)]
mod imp {
    use std::path::PathBuf;
    use std::process::ExitCode;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use serapis_hypervisor::{
        AudioMode, Backend, ConsoleKind, ConsolePort, GpuMode, LaunchSpec, NetMode,
    };
    use serapis_supervisor::process;
    use serapis_supervisor::run::{Outcome, RunConfig, run};
    use serapis_vmm_control::{ControlError, VmmControl};
    use tokio::net::UnixListener;
    use tokio::time::timeout;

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

    /// Kills the sensors child when `serve` returns, however it returns, so an error path does
    /// not orphan the `python3` process.
    struct ChildGuard(std::process::Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    struct Args {
        crosvm: PathBuf,
        root: PathBuf,
        kernel: PathBuf,
        initrd: PathBuf,
        blocks: Vec<PathBuf>,
        vsock_cid: Option<u32>,
        no_usb: bool,
        no_smt: bool,
        memory_mb: u32,
        profile: String,
        token: u64,
        handshake_timeout: u64,
        handshake_attempts: u32,
        boot_timeout: u64,
        gpu_argument: Option<String>,
        x_display: Option<String>,
        disable_sandbox: bool,
        sensors: bool,
        sensors_host: PathBuf,
        console_input: Option<PathBuf>,
        transfer_port: Option<u8>,
        transfer_input: Option<PathBuf>,
        shared_dir: Option<PathBuf>,
        audio: Option<AudioMode>,
        print_argv: bool,
    }

    impl Args {
        fn parse() -> Result<Self, String> {
            let mut crosvm = None;
            let mut root = None;
            let mut kernel = None;
            let mut initrd = None;
            let mut blocks: Vec<PathBuf> = Vec::new();
            let mut vsock_cid = None;
            let mut no_usb = false;
            let mut no_smt = false;
            let mut memory_mb = 2048;
            let mut profile = "phone".to_owned();
            let mut token = None;
            let mut handshake_timeout: u64 = 2;
            let mut handshake_attempts: u32 = 3;
            let mut boot_timeout: u64 = 90;
            let mut gpu_argument = None;
            let mut x_display = None;
            let mut disable_sandbox = false;
            let mut sensors = false;
            let mut sensors_host = PathBuf::from("tools/m0/sensors_host.py");
            let mut console_input = None;
            let mut transfer_port: Option<u8> = None;
            let mut transfer_input = None;
            let mut shared_dir = None;
            let mut audio = None;
            let mut print_argv = false;

            let mut args = std::env::args().skip(1);
            while let Some(flag) = args.next() {
                let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
                match flag.as_str() {
                    "--crosvm" => crosvm = Some(PathBuf::from(value()?)),
                    "--root" => root = Some(PathBuf::from(value()?)),
                    "--kernel" => kernel = Some(PathBuf::from(value()?)),
                    "--initrd" => initrd = Some(PathBuf::from(value()?)),
                    "--block" => blocks.push(PathBuf::from(value()?)),
                    "--vsock-cid" => {
                        vsock_cid = Some(
                            value()?
                                .parse()
                                .map_err(|_| "--vsock-cid needs a number".to_owned())?,
                        );
                    }
                    "--no-usb" => no_usb = true,
                    "--no-smt" => no_smt = true,
                    "--handshake-timeout" => {
                        handshake_timeout = value()?
                            .parse()
                            .map_err(|_| "--handshake-timeout needs seconds".to_owned())?;
                    }
                    "--handshake-attempts" => {
                        handshake_attempts = value()?
                            .parse()
                            .map_err(|_| "--handshake-attempts needs a number".to_owned())?;
                    }
                    "--boot-timeout" => {
                        boot_timeout = value()?
                            .parse()
                            .map_err(|_| "--boot-timeout needs seconds".to_owned())?;
                    }
                    "--gpu-argument" => gpu_argument = Some(value()?),
                    "--x-display" => x_display = Some(value()?),
                    "--disable-sandbox" => disable_sandbox = true,
                    "--sensors" => sensors = true,
                    "--sensors-host" => sensors_host = PathBuf::from(value()?),
                    "--console-input" => console_input = Some(PathBuf::from(value()?)),
                    "--transfer-port" => {
                        transfer_port = Some(
                            value()?
                                .parse()
                                .map_err(|_| "--transfer-port needs a number".to_owned())?,
                        );
                    }
                    "--transfer-input" => transfer_input = Some(PathBuf::from(value()?)),
                    "--shared-dir" => shared_dir = Some(PathBuf::from(value()?)),
                    "--audio" => {
                        audio = match value()?.as_str() {
                            "none" => None,
                            "null" => Some(AudioMode::Null),
                            "default" => Some(AudioMode::Default),
                            other => return Err(format!("unknown --audio value: {other}")),
                        }
                    }
                    "--print-argv" => print_argv = true,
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
                blocks: if blocks.is_empty() {
                    return Err("at least one --block is required".to_owned());
                } else {
                    blocks
                },
                vsock_cid,
                no_usb,
                no_smt,
                memory_mb,
                profile,
                token: token.unwrap_or_else(default_token),
                handshake_timeout,
                handshake_attempts,
                boot_timeout,
                gpu_argument,
                x_display,
                disable_sandbox,
                sensors,
                sensors_host,
                console_input,
                transfer_port,
                transfer_input,
                shared_dir,
                audio,
                print_argv,
            })
        }
    }

    fn default_token() -> u64 {
        // A CSPRNG, not the clock: control-api.md defines the token as the session secret.
        use std::io::Read;
        let mut bytes = [0u8; 8];
        if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
            if file.read_exact(&mut bytes).is_ok() {
                return u64::from_le_bytes(bytes);
            }
        }
        // Fallback only when /dev/urandom is unavailable; the supervisor still needs a token.
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos() as u64)
            .unwrap_or(0)
    }

    #[tokio::main]
    pub async fn main() -> ExitCode {
        match serve().await {
            Ok(Outcome::Shutdown) => ExitCode::SUCCESS,
            Ok(Outcome::Restart) => {
                eprintln!(
                    "serapis-supervisor: watchdog requested a restart; run the supervisor again"
                );
                ExitCode::from(1)
            }
            Err(error) => {
                eprintln!("serapis-supervisor: {error}");
                ExitCode::from(1)
            }
        }
    }

    async fn serve() -> Result<Outcome, Box<dyn std::error::Error>> {
        let args = Args::parse().map_err(std::io::Error::other)?;
        std::fs::create_dir_all(&args.root)?;

        let rpc_path = args.root.join("hvc3.sock");
        let events_path = args.root.join("hvc4.sock");
        let control_socket = args.root.join("crosvm.sock");
        for path in [&rpc_path, &events_path, &control_socket] {
            let _ = std::fs::remove_file(path);
        }

        let mut sensor_fifos = None;
        let _sensors_guard = if args.sensors {
            let control_out = args.root.join("sensors_control.out");
            let control_in = args.root.join("sensors_control.in");
            let data_out = args.root.join("sensors_data.out");
            let data_in = args.root.join("sensors_data.in");
            for fifo in [&control_out, &control_in, &data_out, &data_in] {
                make_fifo(fifo)?;
            }
            let child = std::process::Command::new("python3")
                .arg(&args.sensors_host)
                .arg(&control_out)
                .arg(&control_in)
                .arg(&data_out)
                .arg(&data_in)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()?;
            sensor_fifos = Some((control_out, control_in, data_out, data_in));
            Some(ChildGuard(child))
        } else {
            None
        };

        let mut consoles = Vec::with_capacity(20);
        for hvc in 0..20u8 {
            let port = match hvc {
                0 => ConsolePort {
                    hvc,
                    path: args.root.join("hvc0.log"),
                    kind: ConsoleKind::File,
                    console: true,
                },
                2 => ConsolePort {
                    hvc,
                    path: args.root.join("hvc2.log"),
                    kind: ConsoleKind::File,
                    console: false,
                },
                3 => ConsolePort {
                    hvc,
                    path: rpc_path.clone(),
                    kind: ConsoleKind::UnixStreamTwoWay,
                    console: false,
                },
                4 => ConsolePort {
                    hvc,
                    path: events_path.clone(),
                    kind: ConsoleKind::UnixStream,
                    console: false,
                },
                _ => ConsolePort {
                    hvc,
                    path: PathBuf::new(),
                    kind: ConsoleKind::Sink,
                    console: false,
                },
            };
            consoles.push(port);
        }

        if let Some((control_out, control_in, data_out, data_in)) = &sensor_fifos {
            consoles[18] = ConsolePort {
                hvc: 18,
                path: control_out.clone(),
                kind: ConsoleKind::FileTwoWay {
                    input: control_in.clone(),
                },
                console: false,
            };
            consoles[19] = ConsolePort {
                hvc: 19,
                path: data_out.clone(),
                kind: ConsoleKind::FileTwoWay {
                    input: data_in.clone(),
                },
                console: false,
            };
        }

        let _console_keepalive = if let Some(input) = &args.console_input {
            make_fifo(input)?;
            consoles[0] = ConsolePort {
                hvc: 0,
                path: args.root.join("hvc0.log"),
                kind: ConsoleKind::FileTwoWay {
                    input: input.clone(),
                },
                console: true,
            };
            // A FIFO read-open blocks until a writer exists, and crosvm opens the input for
            // reading. Holding one writer open lets crosvm start; an outside writer can still
            // append commands.
            Some(
                std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(input)?,
            )
        } else {
            None
        };

        let _transfer_keepalive =
            if let (Some(port), Some(input)) = (args.transfer_port, &args.transfer_input) {
                // 3 and 4 carry the RPC and event channels; 18 and 19 carry the sensors. A
                // transfer port there would replace a working channel with a log file. Validate
                // before `make_fifo`, so a rejected port leaves no FIFO behind.
                if matches!(port, 3 | 4) {
                    return Err(std::io::Error::other(format!(
                        "--transfer-port {port} is reserved for the RPC/event channels"
                    ))
                    .into());
                }
                if args.sensors && matches!(port, 18 | 19) {
                    return Err(std::io::Error::other(format!(
                        "--transfer-port {port} is reserved for the sensors channels"
                    ))
                    .into());
                }
                let slot = consoles.get_mut(port as usize).ok_or_else(|| {
                    std::io::Error::other(format!("--transfer-port {port} is out of range (0-19)"))
                })?;
                make_fifo(input)?;
                *slot = ConsolePort {
                    hvc: port,
                    path: args.root.join(format!("hvc{port}.log")),
                    kind: ConsoleKind::FileTwoWay {
                        input: input.clone(),
                    },
                    console: false,
                };
                Some(
                    std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .open(input)?,
                )
            } else {
                None
            };

        // crosvm accepts `backend=2d` in any case, so match the argument case-insensitively.
        let gpu_argument = args.gpu_argument.as_deref().map(str::to_ascii_lowercase);
        let gpu_mode = match gpu_argument.as_deref() {
            Some(argument) if argument.contains("backend=gfxstream") => GpuMode::Host,
            Some(argument) if argument.contains("backend=2d") => GpuMode::Guest,
            _ => GpuMode::None,
        };
        let spec = LaunchSpec {
            backend: Backend::Kvm,
            kernel: args.kernel.clone(),
            initrd: args.initrd.clone(),
            blocks: args.blocks.clone(),
            vsock_cid: args.vsock_cid,
            no_usb: args.no_usb,
            no_smt: args.no_smt,
            earlycon: true,
            control_socket,
            serial: args.root.join("serial.log"),
            consoles,
            kernel_cmdline: format!(
                "console=hvc0 androidboot.serapis_profile={} androidboot.serapis_gpu_mode={gpu_mode}",
                args.profile
            ),
            memory_mb: args.memory_mb,
            vcpus: 4,
            gpu: gpu_mode,
            gpu_argument: args.gpu_argument.clone(),
            x_display: args.x_display.clone(),
            disable_sandbox: args.disable_sandbox,
            shared_dir: args.shared_dir.clone(),
            net: NetMode::Slirp,
            audio: args.audio,
        };

        if args.print_argv {
            for arg in spec.argv_display() {
                println!("{arg}");
            }
        }

        let violations = spec.validate();
        if !violations.is_empty() {
            return Err(
                std::io::Error::other(format!("invalid launch spec: {violations:?}")).into(),
            );
        }

        // crosvm is the client: it connects to an existing socket, so bind before spawning.
        let rpc_listener = UnixListener::bind(&rpc_path)?;
        let events_listener = UnixListener::bind(&events_path)?;

        // The control socket is how the CLI and the Shell reach the guest. The supervisor is a
        // transparent hop: it forwards each request on the hvc3 stream it already owns.
        let control_path = args.root.join("control.sock");
        let _ = std::fs::remove_file(&control_path);
        let control_listener = UnixListener::bind(&control_path)?;
        println!("control socket {}", control_path.display());
        let (client_tx, mut client_rx) = tokio::sync::mpsc::channel(4);
        tokio::spawn(async move {
            while let Ok((stream, _)) = control_listener.accept().await {
                if client_tx.send(stream).await.is_err() {
                    break;
                }
            }
        });

        let mut child = process::command(&spec, &args.crosvm).spawn()?;
        println!("crosvm pid {}", child.id());

        let accepted = async {
            let (rpc, _) = rpc_listener.accept().await?;
            let (events, _) = events_listener.accept().await?;
            Ok::<_, std::io::Error>((rpc, events))
        };
        let (mut rpc, events) = match timeout(Duration::from_secs(15), accepted).await {
            Ok(result) => result?,
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(
                    std::io::Error::other("crosvm did not connect to hvc3 and hvc4").into(),
                );
            }
        };

        let mut config = RunConfig::new(args.token);
        config.handshake_timeout = Duration::from_secs(args.handshake_timeout);
        config.handshake_attempts = args.handshake_attempts;
        config.boot_timeout = Duration::from_secs(args.boot_timeout);
        let outcome = run(&mut rpc, events, NoopControl, &mut client_rx, config).await;

        // The clean stop is the control socket; it arrives with the shell (Task 10).
        let _ = child.kill();
        let _ = child.wait();
        // `_sensors_guard` kills the sensors process when `serve` returns.
        let _ = std::fs::remove_file(&rpc_path);
        let _ = std::fs::remove_file(&events_path);
        let _ = std::fs::remove_file(&control_path);

        match outcome {
            Ok(outcome) => {
                println!("outcome: {outcome:?}");
                Ok(outcome)
            }
            Err(error) => Err(Box::new(error)),
        }
    }

    fn make_fifo(path: &std::path::Path) -> std::io::Result<()> {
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
}

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    imp::main()
}

#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    eprintln!("serapis-supervisor needs a Unix host");
    std::process::ExitCode::from(3)
}
