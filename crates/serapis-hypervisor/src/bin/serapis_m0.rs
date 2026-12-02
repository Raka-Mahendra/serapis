//! Pengemudi M0.
//!
//! Dua pekerjaan saja: mencetak rencana peluncuran yang bisa diperiksa manusia, dan
//! menilai bukti satu percobaan. Ia tidak menjalankan crosvm — perintah yang dijalankan
//! tetap diketik atau dipanggil dari skrip, supaya setiap langkah M0 bisa diulang tangan.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use serapis_hypervisor::probe::{self, Evidence};
use serapis_hypervisor::{Backend, GpuMode, LaunchSpec, image};

const USAGE: &str = "\
serapis-m0 — pengemudi feasibility spike

  serapis-m0 plan --backend <kvm|whpx> --root <dir> [--mem <mb>] [--profile <nama>]
                  [--gpu host|guest|none]
  serapis-m0 assess --log <berkas> [--booted] [--screencap] [--frames <n>] [--fps <n>]
  serapis-m0 image build --vendor <dir> --out <dir> [--bootconfig <berkas>]

plan    mencetak argumen crosvm dan menulis plan.json di --root
assess  mengklasifikasikan satu percobaan ke hipotesis A/B/C/D
image   menyusun kernel, ramdisk, dan disk mentah untuk boot kernel langsung

Kode keluar: 0 lulus, 1 gagal, 2 pemakaian salah, 3 prasyarat tidak terpenuhi.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("plan") => run_plan(&args[1..]),
        Some("assess") => run_assess(&args[1..]),
        Some("image") => run_image(&args[1..]),
        Some("--help" | "-h") | None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown command: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run_plan(args: &[String]) -> ExitCode {
    let mut backend = None;
    let mut root = None;
    let mut memory_mb = 3072;
    let mut profile = "phone".to_owned();
    let mut gpu = GpuMode::None;

    let mut index = 0;
    while index < args.len() {
        let Some(value) = args.get(index + 1) else {
            eprintln!("opsi {} butuh nilai", args[index]);
            return ExitCode::from(2);
        };
        match args[index].as_str() {
            "--backend" => backend = Backend::from_name(value),
            "--root" => root = Some(PathBuf::from(value)),
            "--mem" => memory_mb = value.parse().unwrap_or(0),
            "--profile" => profile.clone_from(value),
            "--gpu" => gpu = GpuMode::from_name(value).unwrap_or(GpuMode::None),
            other => {
                eprintln!("opsi tidak dikenal: {other}");
                return ExitCode::from(2);
            }
        }
        index += 2;
    }

    let (Some(backend), Some(root)) = (backend, root) else {
        eprintln!("--backend dan --root wajib diisi\n\n{USAGE}");
        return ExitCode::from(2);
    };
    if !backend.is_crosvm() {
        eprintln!("backend qemu memakai jalur argumen sendiri; M0 hanya menjalankan crosvm");
        return ExitCode::from(3);
    }

    let spec = LaunchSpec::headless_m0(backend, &root, memory_mb, &profile).with_gpu(gpu);
    let violations = spec.validate();
    if !violations.is_empty() {
        for violation in &violations {
            eprintln!("pelanggaran: {violation:?}");
        }
        return ExitCode::from(3);
    }

    println!("crosvm {}", shell_join(&spec.argv_display()));
    println!(
        "\n# kendali VMM: crosvm_control ke {}",
        spec.control_socket.display()
    );
    println!(
        "# mode grafis: {} (tanpa --gpu berarti tanpa perangkat GPU)",
        spec.gpu
    );

    if let Err(error) = fs::create_dir_all(&root) {
        eprintln!("tidak bisa membuat {}: {error}", root.display());
        return ExitCode::from(1);
    }

    let argv = spec.argv_display();
    if let Err(error) = fs::write(root.join("argv.txt"), argv.join("\n") + "\n") {
        eprintln!("tidak bisa menulis argv.txt: {error}");
        return ExitCode::from(1);
    }
    let plan = format!(
        "{{\n  \"backend\": \"{}\",\n  \"gpu\": \"{}\",\n  \"memory_mb\": {},\n  \"vcpus\": {},\n  \"net\": \"{}\",\n  \"argv\": {}\n}}\n",
        backend,
        spec.gpu,
        spec.memory_mb,
        spec.vcpus,
        spec.net.as_str(),
        json_array(&spec.argv_display())
    );
    if let Err(error) = fs::write(root.join("plan.json"), plan) {
        eprintln!("tidak bisa menulis plan.json: {error}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn run_image(args: &[String]) -> ExitCode {
    let mut vendor: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut bootconfig: Option<PathBuf> = None;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "build" => {}
            "--vendor" | "--out" | "--bootconfig" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("opsi {} butuh nilai", args[index]);
                    return ExitCode::from(2);
                };
                match args[index].as_str() {
                    "--vendor" => vendor = Some(PathBuf::from(value)),
                    "--out" => out = Some(PathBuf::from(value)),
                    _ => bootconfig = Some(PathBuf::from(value)),
                }
                index += 1;
            }
            other => {
                eprintln!("opsi tidak dikenal: {other}\n\n{USAGE}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    let (Some(vendor), Some(out)) = (vendor, out) else {
        eprintln!("--vendor dan --out wajib diisi\n\n{USAGE}");
        return ExitCode::from(2);
    };

    // Tanpa --bootconfig, build memakai data/bootconfig.txt yang ikut dikompilasi.
    let override_text = match bootconfig {
        Some(path) => match fs::read(&path) {
            Ok(text) => Some(text),
            Err(error) => {
                eprintln!("tidak bisa membaca {}: {error}", path.display());
                return ExitCode::from(1);
            }
        },
        None => None,
    };

    match image::build(&vendor, &out, override_text.as_deref()) {
        Ok(artifacts) => {
            for artifact in artifacts {
                println!(
                    "{:<24} {:>12}  {}",
                    artifact.name, artifact.bytes, artifact.note
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("image build failed: {error}");
            ExitCode::from(1)
        }
    }
}

fn run_assess(args: &[String]) -> ExitCode {
    let mut log_path = None;
    let mut evidence = Evidence::default();
    let mut boot_claimed = false;
    let mut screencap_claimed = false;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--booted" => boot_claimed = true,
            "--screencap" => screencap_claimed = true,
            "--frames" | "--fps" | "--log" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("opsi {} butuh nilai", args[index]);
                    return ExitCode::from(2);
                };
                match args[index].as_str() {
                    "--log" => log_path = Some(PathBuf::from(value)),
                    "--frames" => evidence.window_frames = value.parse().unwrap_or(0),
                    _ => evidence.fps = value.parse().ok(),
                }
                index += 1;
            }
            other => {
                eprintln!("opsi tidak dikenal: {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    let Some(path) = log_path else {
        eprintln!("--log wajib diisi\n\n{USAGE}");
        return ExitCode::from(2);
    };
    let log = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("tidak bisa membaca {}: {error}", path.display());
            return ExitCode::from(1);
        }
    };

    // Klaim pemanggil harus bisa dibuktikan berkas yang diberikan. Tanpa gerbang ini,
    // `--booted --screencap --frames 1` mencetak `lulus` untuk run yang tidak pernah boot.
    if evidence.window_frames > 0 && !screencap_claimed {
        eprintln!(
            "--frames {} tanpa --screencap tidak bermakna",
            evidence.window_frames
        );
        return ExitCode::from(2);
    }
    if boot_claimed && !probe::log_shows_boot(&log) {
        eprintln!(
            "--booted diberikan, tetapi {} tidak memuat penanda boot \
             (boot_completed atau SurfaceFlinger yang selesai membaca); \
             jalankan ulang tanpa --booted atau pakai log guest yang lain",
            path.display()
        );
        return ExitCode::from(2);
    }
    if boot_claimed && !log.contains("zygote") {
        eprintln!(
            "{} memuat penanda boot tanpa jejak zygote; bukan log guest lengkap",
            path.display()
        );
        return ExitCode::from(2);
    }

    evidence.log = &log;
    evidence.guest_booted = probe::log_shows_boot(&log);
    evidence.screenshot_nonblank = screencap_claimed;

    let verdict = probe::assess(&evidence);
    println!("hipotesis: {}", verdict.hypothesis);
    for line in &verdict.evidence {
        println!("bukti:     {line}");
    }
    println!("tindakan:  {}", verdict.hypothesis.advice());

    if verdict.is_pass() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn shell_join(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if arg.contains(' ') {
                format!("\"{arg}\"")
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn json_array(items: &[String]) -> String {
    let body = items
        .iter()
        .map(|item| format!("\"{}\"", item.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{body}]")
}
