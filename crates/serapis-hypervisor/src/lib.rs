//! Batas antara supervisor dan hypervisor.
//!
//! Modul ini tidak menjalankan VM. Ia menyusun deskripsi peluncuran dan
//! menerjemahkannya menjadi argumen crosvm, sehingga bagian yang paling mahal
//! diubah — nomor kanal `hvc`, mode grafis, batas memori — dapat diuji tanpa
//! hypervisor, tanpa image, dan tanpa Windows.
//!
//! Nama argumen crosvm di sini adalah **hipotesis yang divalidasi di M0** terhadap
//! `crosvm run --help` dari binary yang benar-benar dipakai. Yang tidak boleh
//! berubah adalah invariannya, bukan ejaan flag-nya: lihat [`LaunchSpec::validate`].

pub mod image;
pub mod probe;

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

/// Kanal RPC host↔guest. Nomornya adalah kontrak (ADR-0004, R15).
pub const HVC_KERNEL_LOG: u8 = 0;
pub const HVC_CONSOLE: u8 = 1;
pub const HVC_LOGCAT: u8 = 2;
pub const HVC_RPC: u8 = 3;
pub const HVC_EVENT: u8 = 4;

/// Seluruh kanal yang wajib ada pada mode akselerasi.
pub const REQUIRED_CHANNELS: [u8; 5] =
    [HVC_KERNEL_LOG, HVC_CONSOLE, HVC_LOGCAT, HVC_RPC, HVC_EVENT];

/// RAM guest minimum yang masih bisa menjalankan Android 15 dengan UI.
pub const MIN_MEMORY_MB: u32 = 1024;

/// Batas atas yang diterima supervisor tanpa peringatan eksplisit.
pub const MEMORY_WARN_MB: u32 = 8192;

/// Hypervisor yang bisa dipakai. QEMU adalah fallback Windows (dokumen desain §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Backend {
    Kvm,
    Whpx,
    Qemu,
}

impl Backend {
    pub const ALL: [Backend; 3] = [Backend::Kvm, Backend::Whpx, Backend::Qemu];

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "kvm" => Some(Backend::Kvm),
            "whpx" => Some(Backend::Whpx),
            "qemu" => Some(Backend::Qemu),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Kvm => "kvm",
            Backend::Whpx => "whpx",
            Backend::Qemu => "qemu",
        }
    }

    /// Dokumentasi crosvm menandai WHPX "Tested upstream: no".
    /// Nilai ini dipakai untuk memutuskan apakah kegagalan boleh disebut bug
    /// lingkungan atau harus dilaporkan sebagai risiko proyek.
    pub fn upstream_tested(self) -> bool {
        matches!(self, Backend::Kvm)
    }

    /// Hanya crosvm yang punya `trait Hypervisor` di sini; QEMU adalah backend
    /// terpisah yang tidak memakai jalur argumen yang sama.
    pub fn is_crosvm(self) -> bool {
        !matches!(self, Backend::Qemu)
    }
}

impl fmt::Display for Backend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Mode grafis. Pemetaan ke flag crosvm mengikuti Cuttlefish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMode {
    /// gfxstream ke GPU host. Jalur default; satu-satunya yang butuh pengukuran M0.
    Host,
    /// SwiftShader di dalam guest. Satu-satunya mode yang boleh dipakai snapshot.
    Guest,
    /// Tanpa perangkat GPU. Dipakai untuk langkah boot headless di M0.
    None,
}

impl GpuMode {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "host" => Some(GpuMode::Host),
            "guest" => Some(GpuMode::Guest),
            "none" => Some(GpuMode::None),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            GpuMode::Host => "host",
            GpuMode::Guest => "guest",
            GpuMode::None => "none",
        }
    }

    /// `--gpu` crosvm; `None` berarti flag tidak dikirim sama sekali.
    pub fn crosvm_backend(self) -> Option<&'static str> {
        match self {
            GpuMode::Host => Some("gfxstream"),
            GpuMode::Guest => Some("2d"),
            GpuMode::None => None,
        }
    }
}

impl fmt::Display for GpuMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Satu port virtio-console. `hvc` adalah nomor yang dilihat guest sebagai `/dev/hvcN`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsolePort {
    pub hvc: u8,
    pub path: PathBuf,
}

/// Mode jaringan. Tidak ada mode yang mendengarkan di antarmuka host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetMode {
    Slirp,
    None,
}

impl NetMode {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "slirp" => Some(NetMode::Slirp),
            "none" => Some(NetMode::None),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            NetMode::Slirp => "slirp",
            NetMode::None => "none",
        }
    }
}

/// Kegagalan validasi. Setiap varian harus bisa dipetakan ke satu pesan pengguna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    DuplicateChannel(u8),
    MissingChannel(u8),
    UnknownChannel(u8),
    MemoryTooLow(u32),
    MemoryAboveBudget(u32),
    NoCpu,
    TooManyCpus(u8),
    VsockOnMandatoryPath,
    /// `--shared-dir` tidak ada di `crosvm run --help` Windows (cfg android/linux).
    SharedDirNeedsUnix,
    /// Jalur dipakai di dalam daftar `key=value` yang dipisah koma.
    PathNotEncodable,
}

/// Deskripsi satu peluncuran VM. Nilainya tidak bergantung pada OS, kecuali jalur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub backend: Backend,
    pub kernel: PathBuf,
    pub initrd: PathBuf,
    pub disk: PathBuf,
    /// Soket kendali yang dibaca `crosvm_control` (ADR-0004).
    pub control_socket: PathBuf,
    /// Log serial mentah. Satu-satunya bukti yang tersisa saat kernel panic sebelum
    /// virtio-console hidup.
    pub serial: PathBuf,
    pub consoles: Vec<ConsolePort>,
    pub kernel_cmdline: String,
    pub memory_mb: u32,
    pub vcpus: u8,
    pub gpu: GpuMode,
    pub shared_dir: Option<PathBuf>,
    pub net: NetMode,
}

impl LaunchSpec {
    /// Peluncuran M0 langkah 2: boot headless, tanpa GPU, tanpa folder bersama.
    pub fn headless_m0(backend: Backend, root: &Path, memory_mb: u32, profile: &str) -> Self {
        Self {
            backend,
            kernel: root.join("kernel.bin"),
            initrd: root.join("vendor_ramdisk.cpio.gz"),
            disk: root.join("super.raw"),
            control_socket: root.join("crosvm.sock"),
            serial: root.join("serial.log"),
            consoles: REQUIRED_CHANNELS
                .iter()
                .map(|&hvc| ConsolePort {
                    hvc,
                    path: root.join(format!("hvc{hvc}.log")),
                })
                .collect(),
            kernel_cmdline: format!(
                "console=hvc{HVC_KERNEL_LOG} androidboot.serapis_profile={profile} \
                 androidboot.serapis_gpu_mode=none"
            ),
            memory_mb,
            vcpus: 4,
            gpu: GpuMode::None,
            shared_dir: None,
            net: NetMode::Slirp,
        }
    }

    /// Mengganti mode grafis sekaligus memperbarui properti boot yang dilihat guest.
    /// Tanpa ini, guest akan melaporkan `gpu_mode=none` pada percobaan gfxstream, dan
    /// laporan M0 menjadi bohong.
    pub fn with_gpu(mut self, gpu: GpuMode) -> Self {
        self.gpu = gpu;
        self.kernel_cmdline = self.kernel_cmdline.replace(
            "androidboot.serapis_gpu_mode=none",
            &format!("androidboot.serapis_gpu_mode={gpu}"),
        );
        self
    }

    /// Melanggar invarian berarti VM tidak boleh dijalankan sama sekali.
    pub fn validate(&self) -> Vec<Violation> {
        let mut out = Vec::new();

        let mut seen = Vec::with_capacity(self.consoles.len());
        for port in &self.consoles {
            if port.hvc > HVC_EVENT {
                out.push(Violation::UnknownChannel(port.hvc));
            }
            if seen.contains(&port.hvc) {
                out.push(Violation::DuplicateChannel(port.hvc));
            }
            seen.push(port.hvc);
        }
        for required in REQUIRED_CHANNELS {
            if !seen.contains(&required) {
                out.push(Violation::MissingChannel(required));
            }
        }

        if self.memory_mb < MIN_MEMORY_MB {
            out.push(Violation::MemoryTooLow(self.memory_mb));
        }
        if self.memory_mb > MEMORY_WARN_MB {
            out.push(Violation::MemoryAboveBudget(self.memory_mb));
        }
        if self.vcpus == 0 {
            out.push(Violation::NoCpu);
        }
        if self.vcpus > 32 {
            out.push(Violation::TooManyCpus(self.vcpus));
        }
        // vsock bukan bagian dari jalur wajib; munculnya di sini berarti ada yang
        // menyalin konfigurasi lama ke kode baru.
        if self.kernel_cmdline.to_ascii_lowercase().contains("vsock") {
            out.push(Violation::VsockOnMandatoryPath);
        }

        // `crosvm run --help` Windows tidak memuat `--shared-dir`; sumbernya
        // `#[cfg(any(target_os = "android", target_os = "linux"))]`.
        if self.backend == Backend::Whpx && self.shared_dir.is_some() {
            out.push(Violation::SharedDirNeedsUnix);
        }

        // `--block` dan `--serial` menanam jalur di dalam daftar dipisah koma.
        let embedded = std::iter::once(&self.disk)
            .chain(std::iter::once(&self.serial))
            .chain(self.consoles.iter().map(|port| &port.path));
        if embedded.into_iter().any(|path| !embeddable(path)) {
            out.push(Violation::PathNotEncodable);
        }

        out
    }

    /// Argumen `crosvm`, tanpa nama program. Urutan deterministik supaya bisa di-snapshot.
    ///
    /// Ejaan setiap flag berasal dari `crosvm run --help` pada pin `80376d9`
    /// (lihat `docs/reference/crosvm-flags.md`).
    pub fn argv(&self) -> Vec<OsString> {
        let mut args: Vec<OsString> = vec!["run".into()];

        push(&mut args, "--initrd", &self.initrd);
        args.push("--block".into());
        args.push(format!("path={}", self.disk.display()).into());
        args.push("--params".into());
        args.push(self.kernel_cmdline.clone().into());
        args.push("--mem".into());
        args.push(format!("size={}", self.memory_mb).into());
        args.push("--cpus".into());
        args.push(format!("num-cores={}", self.vcpus).into());

        let mut consoles = self.consoles.clone();
        consoles.sort_by_key(|port| port.hvc);
        for port in &consoles {
            args.push("--serial".into());
            args.push(console_serial(port).into());
        }

        args.push("--serial".into());
        args.push(format!("hardware=serial,type=file,path={}", self.serial.display()).into());

        push(&mut args, "--socket", &self.control_socket);

        if let Some(backend) = self.gpu.crosvm_backend() {
            args.push("--gpu".into());
            args.push(format!("backend={backend}").into());
        }
        // `--shared-dir` hanya ada di build Linux/Android.
        if self.backend == Backend::Kvm {
            if let Some(dir) = &self.shared_dir {
                push(&mut args, "--shared-dir", dir);
            }
        }
        // `--net` sengaja tidak dikirim: crosvm hanya menerima TAP/host-ip, dan
        // flag itu tidak ada di build Windows. Kebijakan jaringan diputuskan di
        // lapisan supervisor, bukan di sini.

        args.push(self.kernel.as_os_str().to_owned());

        args
    }

    /// Argumen sebagai teks, hanya untuk log dan laporan. Jangan dipakai untuk `exec`.
    pub fn argv_display(&self) -> Vec<String> {
        self.argv()
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }
}

fn push(args: &mut Vec<OsString>, flag: &str, value: &Path) {
    args.push(flag.into());
    args.push(value.as_os_str().to_owned());
}

/// Satu `--serial` untuk virtio-console.
///
/// `num` 1-based dan dipetakan guest ke `/dev/hvc{num-1}` (`arch/src/serial.rs`).
fn console_serial(port: &ConsolePort) -> String {
    format!(
        "hardware=virtio-console,num={},name=hvc{},type=file,path={}",
        port.hvc + 1,
        port.hvc,
        port.path.display()
    )
}

/// `key=value` dipisah koma, jadi koma di dalam jalur akan memecah daftar.
fn embeddable(path: &Path) -> bool {
    path.to_str().is_some_and(|text| !text.contains(','))
}
