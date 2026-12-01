# Rencana M1 — Single-window MVP

> **Untuk pelaksana:** M1 hanya boleh dimulai setelah gate M0 lulus. Bila M0 memutuskan
> Windows pindah ke QEMU atau v1 Linux-only, rencana ini direvisi lebih dulu — jangan
> dijalankan apa adanya.

**Tujuan:** APK dipasang dari host, muncul di daftar, dijalankan, terdengar, dan ditutup —
di satu jendela, di Windows 11 x64 dan Linux x64.

**Arsitektur:** Shell (`eframe`) ↔ Supervisor (tokio) ↔ crosvm. Dua bidang kendali:
`crosvm_control` untuk VMM, `hvc3` untuk Guest Agent. Tidak ada vsock.

**Tech stack:** Rust 2024 (1.100), tokio, serde, sha2, eframe; Kotlin untuk Guest Agent;
crosvm hasil M0.

**Durasi:** 8–10 minggu, part-time.

---

## 0. Prasyarat

| Butir | Syarat |
|---|---|
| Gate M0 | `docs/evidence/2026-12-01-m0-decision.md` menyatakan Windows v1 lulus |
| Kanal `hvc` | lima kanal, atau satu kanal dengan id aliran (lihat temuan M0) |
| Jaringan v1 | ADR mekanisme jaringan dari Tugas 4 M0 sudah ditetapkan (menggantikan asumsi `--net slirp`) |
| Berbagi berkas Windows | mekanisme alternatif diputuskan atau `--shared-dir` ditangani lintas OS (pada pin `80376d9`, `--shared-dir` hanya `cfg(android, linux)`) |
| Binary crosvm | terbukti boot di kedua OS, commit tercatat di `docs/reference/crosvm-flags.md` |
| Image | satu image lokal yang bisa boot, build ID tercatat di berkas bukti M0 |

---

## 1. Peta crate

| Crate | Tanggung jawab | Boleh bergantung pada UI? |
|---|---|---|
| `serapis-core` | profil, konfigurasi, state machine, taksonomi galat, jalur data | tidak |
| `serapis-provision` | kanal image, verifikasi SHA-256, folder pra-instal | tidak |
| `serapis-vmm-control` | FFI `crosvm_control` (satu-satunya `unsafe`) | tidak |
| `serapis-agent-protocol` | bingkai `hvc3` + amplop RPC | tidak |
| `serapis-supervisor` | proses crosvm, handshake, watchdog, doze | tidak |
| `serapis-shell` | satu jendela, blit surface, input, pengaturan | ya |
| `serapis-cli` | binary `serapis` | tidak |
| `guest/agent` | system app Kotlin, server `hvc3` | — |

Aturan dependensi: panah hanya ke bawah menurut tabel. `serapis-supervisor` tidak boleh
mengimpor `serapis-shell`, dan `serapis-core` tidak boleh mengimpor apa pun milik proyek.

## 2. Kebijakan dependensi

1. Setiap crate pihak ketiga baru harus disebut di ADR atau di `docs/reference/`.
2. `unsafe` dilarang di seluruh workspace kecuali `serapis-vmm-control`, yang memakai
   `#![allow(unsafe_code)]` dengan komentar alasannya.
3. Dependensi UI (`eframe`) hanya di `serapis-shell`.
4. Tidak ada dependensi yang menarik arsitektur jaringan baru.

## 3. Daftar tugas

| # | Tugas | Perkiraan | Bukti selesai |
|---|---|---|---|
| 1 | `serapis-core`: profil + validasi | 3 hari | tes unit |
| 2 | `serapis-core`: state machine + timeout | 4 hari | tes properti |
| 3 | `serapis-provision`: kanal + SHA-256 | 4 hari | tes dengan kanal palsu |
| 4 | `serapis-vmm-control`: FFI | 3 hari | pause/resume di VM nyata |
| 5 | Supervisor: spawn + serial + exit | 4 hari | VM mati terdeteksi < 2 s |
| 6 | Protokol: amplop RPC | 3 hari | tes codec |
| 7 | Guest Agent: `getStatus` + `launchApp` + `getScreenshot` | 3 mgg | APK dijalankan dari host |
| 8 | Supervisor: handshake + watchdog + doze | 1 mgg | doze→ready < 1 s |
| 9 | CLI: perintah inti + `--json` | 1 mgg | skrip CI memakai `--json` |
| 10 | Shell: jendela + blit + input | 2 mgg | klik host = tap guest |
| 11 | Audio, clipboard, file picker | 1,5 mgg | klip audio terdengar |
| 12 | Jembatan developer | 1 mgg | `install --reinstall` tanpa reboot |
| 13 | CI L1/L2 + nightly L3 | 1 mgg | PR merah bila kontrak berubah |
| 14 | Uji penerimaan + bukti | 3 hari | berkas bukti M1 |

Urutan pengerjaan: 1 → 2 → 3 → 4 → 5 → 6 → 7 → 8 → 9 → 10 → 11 → 12 → 13 → 14.

---

## 4. Tugas

### Tugas 1 — `serapis-core`: profil dan validasi

**Berkas:**
- Buat: `crates/serapis-core/Cargo.toml`
- Buat: `crates/serapis-core/src/lib.rs`
- Buat: `crates/serapis-core/src/profile.rs`
- Buat: `crates/serapis-core/tests/profile.rs`
- Ubah: `Cargo.toml` (anggota workspace otomatis lewat `crates/*`)

- [ ] **Langkah 1: Tulis tes yang gagal**

`crates/serapis-core/tests/profile.rs`:

```rust
use serapis_core::profile::Profile;

const PHONE: &str = include_str!("../../../profiles/phone.json");

#[test]
fn the_shipped_phone_profile_parses() {
    let profile = Profile::from_json(PHONE).expect("profil bawaan harus valid");
    assert_eq!(profile.name, "phone");
    assert_eq!(profile.display.width, 1080);
}

#[test]
fn a_name_that_does_not_match_the_file_is_rejected() {
    let broken = PHONE.replace("\"phone\"", "\"tablet\"");
    let error = Profile::from_json(&broken).unwrap_err();
    assert!(error.to_string().contains("phone"));
}

#[test]
fn snapshot_requires_guest_graphics() {
    let broken = PHONE
        .replace("\"gpu_mode\": \"host\"", "\"gpu_mode\": \"host\"")
        .replace("\"snapshot_ok\": false", "\"snapshot_ok\": true");

    assert!(Profile::from_json(&broken).is_err());
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-core
```

Yang diharapkan: gagal karena crate dan tipe belum ada.

- [ ] **Langkah 3: Tulis tipe dan pemuat**

`crates/serapis-core/src/profile.rs`:

```rust
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Display {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    pub refresh: u32,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Resources {
    pub vcpus: u8,
    pub memory_mb: u32,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub display: Display,
    pub resources: Resources,
    pub gpu_mode: GpuMode,
    pub snapshot_ok: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GpuMode {
    Host,
    Guest,
    None,
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("JSON profil tidak valid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("profil bernama {name:?} tidak memenuhi aturan: {reason}")]
    Rule { name: String, reason: &'static str },
}

impl Profile {
    pub fn from_json(json: &str) -> Result<Self, ProfileError> {
        let profile: Profile = serde_json::from_str(json)?;
        profile.check()?;
        Ok(profile)
    }

    fn check(&self) -> Result<(), ProfileError> {
        if self.name.is_empty() || !self.name.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(ProfileError::Rule {
                name: self.name.clone(),
                reason: "nama harus huruf kecil ASCII",
            });
        }
        if self.snapshot_ok && self.gpu_mode != GpuMode::Guest {
            return Err(ProfileError::Rule {
                name: self.name.clone(),
                reason: "snapshot hanya sah pada gpu_mode=guest (ADR-0005)",
            });
        }
        if self.resources.vcpus == 0 {
            return Err(ProfileError::Rule {
                name: self.name.clone(),
                reason: "vcpus tidak boleh nol",
            });
        }
        Ok(())
    }

    /// Nama berkas yang sah untuk profil ini.
    pub fn file_name(&self) -> String {
        format!("{}.json", self.name)
    }
}
```

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-core
```

Yang diharapkan: tiga tes lulus.

- [ ] **Langkah 5: Commit**

```bash
git add Cargo.toml crates/serapis-core
git commit -m "feat(core): load and validate device profiles"
```

---

### Tugas 2 — `serapis-core`: state machine dan timeout

**Berkas:**
- Buat: `crates/serapis-core/src/state.rs`
- Buat: `crates/serapis-core/tests/state.rs`

- [ ] **Langkah 1: Tulis tes transisi**

```rust
use serapis_core::state::{Event, State, Supervisor};

#[test]
fn ready_is_unreachable_without_boot_completed() {
    let mut supervisor = Supervisor::new();
    supervisor.apply(Event::Provisioned);
    supervisor.apply(Event::Spawned);

    assert_ne!(supervisor.state(), State::Ready);
}

#[test]
fn a_boot_timeout_restarts_exactly_once() {
    let mut supervisor = Supervisor::new();
    supervisor.apply(Event::Provisioned);
    supervisor.apply(Event::Spawned);
    supervisor.apply(Event::BootTimeout);
    assert_eq!(supervisor.state(), State::Restarting);

    supervisor.apply(Event::Spawned);
    supervisor.apply(Event::BootTimeout);
    assert_eq!(supervisor.state(), State::Failed);
}

#[test]
fn doze_returns_to_ready_without_restarting_the_vm() {
    let mut supervisor = Supervisor::new();
    supervisor.apply(Event::Provisioned);
    supervisor.apply(Event::Spawned);
    supervisor.apply(Event::BootCompleted);
    supervisor.apply(Event::Idle);
    assert_eq!(supervisor.state(), State::Dozing);

    supervisor.apply(Event::Wake);
    assert_eq!(supervisor.state(), State::Ready);
    assert_eq!(supervisor.restarts(), 0);
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-core state
```

- [ ] **Langkah 3: Tulis state machine**

`crates/serapis-core/src/state.rs` — tabel transisi eksplisit, tanpa `match` bertingkat:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Unprovisioned,
    Provisioning,
    Cold,
    Booting,
    Ready,
    Dozing,
    Restarting,
    ShuttingDown,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    ProvisionStart,
    Provisioned,
    Spawned,
    BootCompleted,
    Idle,
    Wake,
    ShutdownRequested,
    BootTimeout,
    AgentDied,
}

#[derive(Debug)]
pub struct Supervisor {
    state: State,
    restarts: u8,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self { state: State::Unprovisioned, restarts: 0 }
    }
}

impl Supervisor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn restarts(&self) -> u8 {
        self.restarts
    }

    pub fn apply(&mut self, event: Event) {
        self.state = match (self.state, event) {
            (State::Unprovisioned, Event::ProvisionStart) => State::Provisioning,
            (State::Provisioning, Event::Provisioned) => State::Cold,
            (State::Cold, Event::Spawned) => State::Booting,
            (State::Booting, Event::BootCompleted) => State::Ready,
            (State::Booting, Event::BootTimeout) if self.restarts == 0 => {
                self.restarts += 1;
                State::Restarting
            }
            (State::Booting, Event::BootTimeout) => State::Failed,
            (State::Restarting, Event::Spawned) => State::Booting,
            (State::Ready, Event::Idle) => State::Dozing,
            (State::Dozing, Event::Wake) => State::Ready,
            (State::Dozing, Event::ShutdownRequested) => State::ShuttingDown,
            (State::ShuttingDown, Event::Provisioned) => State::Cold,
            (State::Ready, Event::AgentDied) | (State::Dozing, Event::AgentDied) => {
                State::Failed
            }
            (state, _) => state,
        };
    }
}
```

- [ ] **Langkah 4: Tambahkan tes properti**

Tambahkan `proptest = "1"` ke `[dev-dependencies]`, lalu di `tests/state.rs`:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn ready_is_never_reached_without_boot_completed(events in prop::collection::vec(0u8..9, 0..40)) {
        let mut supervisor = Supervisor::new();
        for code in events {
            let event = match code {
                0 => Event::ProvisionStart,
                1 => Event::Provisioned,
                2 => Event::Spawned,
                3 => Event::BootCompleted,
                4 => Event::Idle,
                5 => Event::Wake,
                6 => Event::ShutdownRequested,
                7 => Event::BootTimeout,
                _ => Event::AgentDied,
            };
            let previous = supervisor.state();
            supervisor.apply(event);
            if event == Event::BootCompleted {
                prop_assert_eq!(supervisor.state(), State::Ready);
            }
            prop_assert!(previous != State::Ready || supervisor.state() != State::Booting);
        }
    }
}
```

- [ ] **Langkah 5: Jalankan seluruh tes**

```bash
cargo test -p serapis-core
```

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-core
git commit -m "feat(core): add the supervisor state machine"
```

---

### Tugas 3 — `serapis-provision`: kanal image dan SHA-256

**Berkas:**
- Buat: `crates/serapis-provision/Cargo.toml`
- Buat: `crates/serapis-provision/src/lib.rs`
- Buat: `crates/serapis-provision/tests/channel.rs`

Kontrak kanal ada di [image dan kanal distribusi](../reference/images.md).

- [ ] **Langkah 1: Tulis tes pemilihan entri**

```rust
use serapis_provision::channel::{Channel, Entry};

fn entry(datetime: i64, id: &str) -> Entry {
    Entry {
        datetime,
        id: id.to_owned(),
        url: format!("https://example.invalid/{id}.zip"),
        size: 10,
    }
}

#[test]
fn the_newest_entry_wins_and_equal_datetime_means_no_download() {
    let channel = Channel::from_json(
        r#"{"response":[{"datetime":10,"id":"a","url":"https://x/a.zip","size":1}]}"#,
    )
    .unwrap();
    assert_eq!(channel.newest().map(|e| e.id.as_str()), Some("a"));

    let same = Channel { response: vec![entry(10, "a")] };
    assert!(!same.should_download(Some(&entry(10, "a"))));
    assert!(same.should_download(Some(&entry(9, "b"))));
    assert!(same.should_download(None));
}

#[test]
fn a_non_https_url_is_rejected() {
    let json = r#"{"response":[{"datetime":1,"id":"a","url":"http://x/a.zip","size":1}]}"#;
    assert!(Channel::from_json(json).is_err());
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-provision
```

- [ ] **Langkah 3: Tulis kanal dan verifikasi**

`crates/serapis-provision/src/lib.rs`:

```rust
pub mod channel;

use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

#[derive(Debug, thiserror::Error)]
pub enum ProvisionError {
    #[error("ukuran tidak cocok: diharapkan {expected}, diterima {actual}")]
    Size { expected: u64, actual: u64 },
    #[error("SHA-256 tidak cocok untuk {path}")]
    Digest { path: String },
    #[error("gagal membaca {path}: {source}")]
    Io { path: String, source: std::io::Error },
}

/// Menyalin `reader` ke `target` sambil menghitung SHA-256 dan ukuran.
/// Berkas yang gagal verifikasi **dihapus**, bukan disimpan dengan nama lain.
pub fn verify_to(
    mut reader: impl Read,
    target: &Path,
    expected_size: u64,
    expected_sha256: &str,
) -> Result<(), ProvisionError> {
    let mut hasher = Sha256::new();
    let mut written = 0u64;
    let mut file = std::fs::File::create(target).map_err(|source| ProvisionError::Io {
        path: target.display().to_string(),
        source,
    })?;

    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer).map_err(|source| ProvisionError::Io {
            path: target.display().to_string(),
            source,
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        std::io::Write::write_all(&mut file, &buffer[..read]).map_err(|source| {
            ProvisionError::Io { path: target.display().to_string(), source }
        })?;
        written += read as u64;
    }
    drop(file);

    if written != expected_size {
        let _ = std::fs::remove_file(target);
        return Err(ProvisionError::Size { expected: expected_size, actual: written });
    }
    let digest = format!("{:x}", hasher.finalize());
    if !digest.eq_ignore_ascii_case(expected_sha256) {
        let _ = std::fs::remove_file(target);
        return Err(ProvisionError::Digest { path: target.display().to_string() });
    }
    Ok(())
}
```

- [ ] **Langkah 4: Tulis tes verifikasi**

Tambahkan di `tests/channel.rs`:

```rust
#[test]
fn a_corrupt_download_is_deleted_not_kept() {
    let dir = std::env::temp_dir().join(format!("serapis-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("system.zip");

    let result = serapis_provision::verify_to(&b"hello"[..], &target, 5, "deadbeef");
    assert!(result.is_err());
    assert!(!target.exists(), "berkas gagal verifikasi harus dihapus");
}
```

- [ ] **Langkah 5: Jalankan tes**

```bash
cargo test -p serapis-provision
```

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-provision
git commit -m "feat(provision): verify image channels and digests"
```

---

### Tugas 4 — `serapis-vmm-control`: FFI ke `crosvm_control`

**Berkas:**
- Buat: `crates/serapis-vmm-control/Cargo.toml`
- Buat: `crates/serapis-vmm-control/src/lib.rs`
- Buat: `crates/serapis-vmm-control/tests/mock.rs`

Nama simbol dan tanda tangannya diambil dari `docs/reference/control-api.md`, yang diisi di
Tugas 7 M0 dari sumber crosvm. Blok `extern` di bawah menunjukkan **bentuknya**; yang wajib
dipakai adalah nama yang tercatat di dokumen itu.

- [ ] **Langkah 1: Tulis tes dengan mock**

```rust
use serapis_vmm_control::{ControlError, VmmControl};

struct Fake {
    paused: std::cell::Cell<bool>,
    fail: bool,
}

impl VmmControl for Fake {
    fn pause(&self) -> Result<(), ControlError> {
        if self.fail {
            return Err(ControlError::Rejected("pause"));
        }
        self.paused.set(true);
        Ok(())
    }

    fn resume(&self) -> Result<(), ControlError> {
        self.paused.set(false);
        Ok(())
    }

    fn inflate(&self, _bytes: u64) -> Result<(), ControlError> {
        Ok(())
    }
}

#[test]
fn pause_and_resume_are_symmetric() {
    let fake = Fake { paused: std::cell::Cell::new(false), fail: false };
    fake.pause().unwrap();
    assert!(fake.paused.get());
    fake.resume().unwrap();
    assert!(!fake.paused.get());
}

#[test]
fn a_rejected_call_names_the_operation() {
    let fake = Fake { paused: std::cell::Cell::new(false), fail: true };
    assert!(fake.pause().unwrap_err().to_string().contains("pause"));
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-vmm-control
```

- [ ] **Langkah 3: Tulis batas FFI**

`crates/serapis-vmm-control/src/lib.rs`:

```rust
//! Satu-satunya tempat `unsafe` diizinkan (kebijakan dependensi M1 §2).
#![allow(unsafe_code)]

use std::ffi::{CString, c_char};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ControlError {
    #[error("crosvm menolak operasi {0}")]
    Rejected(&'static str),
    #[error("jalur soket memuat byte NUL")]
    PathNul,
    #[error("jalur soket bukan UTF-8")]
    PathEncoding,
}

pub trait VmmControl {
    fn pause(&self) -> Result<(), ControlError>;
    fn resume(&self) -> Result<(), ControlError>;
    /// Menambah memori guest tanpa reboot; `bytes` dalam byte.
    fn inflate(&self, bytes: u64) -> Result<(), ControlError>;
}

#[link(name = "crosvm_control")]
unsafe extern "C" {
    // Nama diambil dari docs/reference/control-api.md (hasil Tugas 7 M0).
    fn crosvm_pause_vm(socket_path: *const c_char) -> bool;
    fn crosvm_resume_vm(socket_path: *const c_char) -> bool;
    fn crosvm_balloon_vm(socket_path: *const c_char, num_bytes: u64) -> bool;
}

#[derive(Debug, Clone)]
pub struct CrosvmControl {
    socket: PathBuf,
}

impl CrosvmControl {
    pub fn new(socket: impl Into<PathBuf>) -> Self {
        Self { socket: socket.into() }
    }

    fn socket_c(&self) -> Result<CString, ControlError> {
        let text = self.socket.to_str().ok_or(ControlError::PathEncoding)?;
        CString::new(text.as_bytes()).map_err(|_| ControlError::PathNul)
    }
}

impl VmmControl for CrosvmControl {
    fn pause(&self) -> Result<(), ControlError> {
        let socket = self.socket_c()?;
        // Aman: `socket` hidup selama panggilan, dan crosvm_control tidak menyimpan
        // pointer setelah kembali.
        if unsafe { crosvm_pause_vm(socket.as_ptr()) } {
            Ok(())
        } else {
            Err(ControlError::Rejected("pause"))
        }
    }

    fn resume(&self) -> Result<(), ControlError> {
        let socket = self.socket_c()?;
        if unsafe { crosvm_resume_vm(socket.as_ptr()) } {
            Ok(())
        } else {
            Err(ControlError::Rejected("resume"))
        }
    }

    fn inflate(&self, bytes: u64) -> Result<(), ControlError> {
        let socket = self.socket_c()?;
        if unsafe { crosvm_balloon_vm(socket.as_ptr(), bytes) } {
            Ok(())
        } else {
            Err(ControlError::Rejected("inflate"))
        }
    }
}

/// Jalur soket yang dipakai supervisor. Satu tempat, supaya tidak ada dua kebenaran.
pub fn socket_path(data_dir: &Path) -> PathBuf {
    data_dir.join("crosvm.sock")
}
```

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-vmm-control
```

- [ ] **Langkah 5: Uji terhadap VM nyata**

Jalankan VM M0, lalu panggil `pause` dan `resume` lewat tes manual yang memakai
`CrosvmControl::new(socket_path)`. Yang diharapkan: `adb shell` menggantung lalu pulih.

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-vmm-control
git commit -m "feat(vmm): wrap the crosvm control ABI"
```

---

### Tugas 5 — Supervisor: spawn, serial, dan deteksi keluar

**Berkas:**
- Buat: `crates/serapis-supervisor/Cargo.toml`
- Buat: `crates/serapis-supervisor/src/process.rs`
- Buat: `crates/serapis-supervisor/tests/process.rs`

- [ ] **Langkah 1: Tulis tes yang gagal**

```rust
use serapis_supervisor::process::{ExitReason, spawn_and_wait};

#[cfg(windows)]
fn failing_shell() -> std::process::Command {
    let mut command = std::process::Command::new("cmd");
    command.args(["/C", "exit 3"]);
    command
}

#[cfg(not(windows))]
fn failing_shell() -> std::process::Command {
    let mut command = std::process::Command::new("sh");
    command.args(["-c", "exit 3"]);
    command
}

#[test]
fn a_non_zero_exit_is_reported_as_a_crash_with_its_code() {
    let reason = spawn_and_wait(failing_shell()).unwrap();
    assert_eq!(reason, ExitReason::Crashed(Some(3)));
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-supervisor
```

- [ ] **Langkah 3: Tulis spawner**

`crates/serapis-supervisor/src/process.rs`:

```rust
use std::process::{Command, ExitStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitReason {
    /// Guest meminta berhenti, atau supervisor yang meminta.
    Clean,
    /// crosvm keluar tanpa diminta. Kode keluar disimpan untuk bundle diagnostik.
    Crashed(Option<i32>),
    /// Dibunuh oleh sinyal (Unix).
    Signalled,
}

#[derive(Debug, thiserror::Error)]
pub enum SpawnError {
    #[error("gagal menjalankan crosvm: {0}")]
    Io(#[from] std::io::Error),
}

/// Menjalankan proses sampai selesai. Untuk supervisor sungguhan, gunakan versi async;
/// fungsi ini adalah inti yang dipakai tes dan alat diagnostik.
pub fn spawn_and_wait(mut command: Command) -> Result<ExitReason, SpawnError> {
    let status = command.status()?;
    Ok(classify(status))
}

pub fn classify(status: ExitStatus) -> ExitReason {
    if status.success() {
        return ExitReason::Clean;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if status.signal().is_some() {
            return ExitReason::Signalled;
        }
    }
    ExitReason::Crashed(status.code())
}
```

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-supervisor
```

- [ ] **Langkah 5: Sambungkan ke `LaunchSpec`**

Tambahkan `fn command(spec: &LaunchSpec, crosvm: &Path) -> Command` yang memakai
`spec.argv()`. Tesnya: argumen yang dihasilkan sama dengan `spec.argv_display()`.

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-supervisor
git commit -m "feat(supervisor): spawn crosvm and classify its exit"
```

---

### Tugas 6 — Protokol: amplop RPC

**Berkas:**
- Ubah: `crates/serapis-agent-protocol/Cargo.toml` (tambah `serde`, `serde_json`)
- Buat: `crates/serapis-agent-protocol/src/rpc.rs`
- Buat: `crates/serapis-agent-protocol/tests/rpc.rs`

- [ ] **Langkah 1: Tulis tes**

```rust
use serapis_agent_protocol::rpc::{Method, Request, Response, decode_request, encode_request};

#[test]
fn a_request_round_trips_with_its_id_and_method() {
    let request = Request {
        id: 7,
        method: Method::LaunchApp,
        params: r#"{"package":"org.example"}"#.to_owned(),
        deadline_ms: 30_000,
    };

    let bytes = encode_request(&request).unwrap();
    let decoded = decode_request(&bytes).unwrap();
    assert_eq!(decoded, request);
}

#[test]
fn a_response_carries_the_same_id_it_answered() {
    let response = Response {
        id: 7,
        ok: false,
        error: Some("package tidak ditemukan".to_owned()),
        result: None,
    };
    let bytes = serapis_agent_protocol::rpc::encode_response(&response).unwrap();
    let decoded = serapis_agent_protocol::rpc::decode_response(&bytes).unwrap();

    assert_eq!(decoded.id, 7);
    assert!(!decoded.ok);
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-agent-protocol rpc
```

- [ ] **Langkah 3: Tulis amplop**

`crates/serapis-agent-protocol/src/rpc.rs`:

```rust
use serde::{Deserialize, Serialize};

use crate::{Frame, Kind, decode, encode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    GetStatus,
    GetProperties,
    ListPackages,
    InstallPackage,
    LaunchApp,
    StopApp,
    GetScreenshot,
    SendTouch,
    SendKey,
    GetClipboard,
    SetClipboard,
    StreamLogcat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: Method,
    /// JSON apa adanya; protokol tidak menafsirkan bentuknya.
    pub params: String,
    pub deadline_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response {
    pub id: u64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum RpcError {
    #[error("frame tidak valid: {0}")]
    Frame(#[from] crate::DecodeError),
    #[error("JSON tidak valid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("jenis frame salah: {0}")]
    WrongKind(Kind),
    #[error("payload terlalu besar atau gagal dikodekan")]
    Encode,
}

pub fn encode_request(request: &Request) -> Result<Vec<u8>, RpcError> {
    let json = serde_json::to_vec(request)?;
    encode(&Frame::new(Kind::RpcRequest, json)).map_err(|_| RpcError::Encode)
}

pub fn decode_request(bytes: &[u8]) -> Result<Request, RpcError> {
    let (frame, _) = decode(bytes)?;
    if frame.kind != Kind::RpcRequest {
        return Err(RpcError::WrongKind(frame.kind));
    }
    Ok(serde_json::from_slice(&frame.payload)?)
}

pub fn encode_response(response: &Response) -> Result<Vec<u8>, RpcError> {
    let json = serde_json::to_vec(response)?;
    encode(&Frame::new(Kind::RpcResponse, json)).map_err(|_| RpcError::Encode)
}

pub fn decode_response(bytes: &[u8]) -> Result<Response, RpcError> {
    let (frame, _) = decode(bytes)?;
    if frame.kind != Kind::RpcResponse {
        return Err(RpcError::WrongKind(frame.kind));
    }
    Ok(serde_json::from_slice(&frame.payload)?)
}
```

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-agent-protocol
```

- [ ] **Langkah 5: Commit**

```bash
git add crates/serapis-agent-protocol
git commit -m "feat(protocol): add the RPC envelope"
```

---

### Tugas 7 — Guest Agent: `getStatus`, `launchApp`, `getScreenshot`

**Berkas:**
- Buat: `guest/agent/build.gradle.kts`
- Buat: `guest/agent/src/main/AndroidManifest.xml`
- Buat: `guest/agent/src/main/java/dev/serapis/agent/HvcServer.kt`
- Buat: `guest/agent/src/main/java/dev/serapis/agent/Commands.kt`

Guest Agent adalah **system app** karena butuh `getScreenshot` dan akses task. Di M1 ia hanya
menangani tiga metode; sisanya ditambahkan setelah alur utama terbukti.

- [ ] **Langkah 1: Tulis kerangka server**

`HvcServer.kt` — loop baca yang sama dengan codec Rust:

```kotlin
package dev.serapis.agent

import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File

private const val MAX_FRAME = 1024 * 1024

class HvcServer(private val device: File) {
    fun run() {
        DataInputStream(device.inputStream().buffered()).use { input ->
            DataOutputStream(device.outputStream().buffered()).use { output ->
                while (true) {
                    val length = try {
                        // Java membaca big-endian; codec Rust memakai little-endian.
                        Integer.reverseBytes(input.readInt())
                    } catch (_: Exception) {
                        return
                    }
                    check(length in 1..MAX_FRAME) { "panjang frame tidak sah: $length" }
                    val kind = input.readUnsignedByte()
                    val payload = ByteArray(length - 1).also { input.readFully(it) }
                    val reply = Commands.dispatch(kind, payload) ?: continue
                    output.writeInt(Integer.reverseBytes(reply.size + 1))
                    output.writeByte(2) // RpcResponse
                    output.write(reply)
                    output.flush()
                }
            }
        }
    }
}
```

Catatan: `input.readInt()` di Java membaca **big-endian**, sedangkan codec Rust memakai
little-endian. Ini jebakan nyata; di Kotlin gunakan `Integer.reverseBytes(input.readInt())`
dan `Integer.reverseBytes(n)` saat menulis. Perbaiki itu di langkah ini, sebelum menulis
`Commands.kt`.

- [ ] **Langkah 2: Tulis dispatcher**

`Commands.kt` — tiga metode, tanpa refleksi:

```kotlin
package dev.serapis.agent

import android.graphics.Bitmap
import java.io.ByteArrayOutputStream

object Commands {
    fun dispatch(kind: Int, payload: ByteArray): ByteArray? {
        if (kind != 1) return null // hanya RpcRequest yang dilayani M1
        val request = Json.parse(payload) // id, method, params
        return when (request.method) {
            "get_status" -> Json.encode(mapOf(
                "boot_state" to "ready",
                "agent_version" to "0.1.0",
            ))
            "launch_app" -> Shell.launch(request.param("package"))
            "get_screenshot" -> {
                val bitmap = Shell.screenshot()
                val out = ByteArrayOutputStream()
                bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
                out.toByteArray()
            }
            else -> Json.error(request.id, "metode tidak dikenal: ${request.method}")
        }
    }
}
```

Catatan: `Json` adalah pembungkus tipis di atas `org.json` yang sudah ada di Android. Ia
hanya punya tiga fungsi: `parse`, `encode`, dan `error`. Buat berkas
`guest/agent/src/main/java/dev/serapis/agent/Json.kt` berisi ketiganya sebelum menulis
`Commands.kt`; jangan menarik dependensi JSON baru.

- [ ] **Langkah 3: Daftarkan sebagai system app**

Di `AndroidManifest.xml`, deklarasikan service `hvc` dan izin `android.permission.MANAGE_ACTIVITY_TASKS`. Tambahkan ke build image lewat `PRODUCT_PACKAGES += SerapisAgent` di product makefile lokal (bukan di repo ini).

- [ ] **Langkah 4: Uji manual**

```bash
adb push SerapisAgent.apk /system/priv-app/SerapisAgent/
adb shell pm install -r /system/priv-app/SerapisAgent/SerapisAgent.apk
adb shell 'am startservice dev.serapis.agent/.AgentService'
adb shell 'logcat -d -s SerapisAgent:*' | tail -5
```

Yang diharapkan: baris log yang menyatakan kanal `hvc3` dibuka. Uji end-to-end dilakukan di
Tugas 9, setelah CLI ada — bukan di sini, karena tanpa CLI balasan hanya bisa dibaca dengan
menulis byte manual, dan itu menguji keterampilan mengetik, bukan protokol.

- [ ] **Langkah 5: Commit**

```bash
git add guest/agent
git commit -m "feat(guest): add the hvc agent skeleton"
```

---

### Tugas 8 — Handshake, watchdog, dan doze

**Berkas:**
- Buat: `crates/serapis-supervisor/src/watchdog.rs`
- Buat: `crates/serapis-supervisor/tests/watchdog.rs`

- [ ] **Langkah 1: Tulis tes dengan waktu palsu**

```rust
use std::time::Duration;

use serapis_supervisor::watchdog::{Heartbeat, WatchdogAction, WatchdogState};

#[tokio::test(start_paused = true)]
async fn three_missed_heartbeats_restart_the_guest_exactly_once() {
    let mut watchdog = WatchdogState::new(Duration::from_secs(1), 3);

    tokio::time::advance(Duration::from_secs(3)).await;
    assert_eq!(watchdog.poll(), WatchdogAction::None);

    tokio::time::advance(Duration::from_secs(2)).await;
    assert_eq!(watchdog.poll(), WatchdogAction::Restart);
    assert_eq!(watchdog.poll(), WatchdogAction::None);
}

#[tokio::test(start_paused = true)]
async fn a_heartbeat_resets_the_deadline() {
    let mut watchdog = WatchdogState::new(Duration::from_secs(1), 3);

    for _ in 0..10 {
        tokio::time::advance(Duration::from_millis(900)).await;
        watchdog.heartbeat(Heartbeat::now());
    }

    assert_eq!(watchdog.poll(), WatchdogAction::None);
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-supervisor watchdog
```

- [ ] **Langkah 3: Tulis watchdog**

`crates/serapis-supervisor/src/watchdog.rs`:

```rust
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct Heartbeat {
    at: Instant,
}

impl Heartbeat {
    pub fn now() -> Self {
        Self { at: Instant::now() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogAction {
    None,
    Restart,
}

#[derive(Debug)]
pub struct WatchdogState {
    interval: Duration,
    misses_before_restart: u32,
    last: Instant,
    restarted: bool,
}

impl WatchdogState {
    pub fn new(interval: Duration, misses_before_restart: u32) -> Self {
        Self {
            interval,
            misses_before_restart,
            last: Instant::now(),
            restarted: false,
        }
    }

    pub fn heartbeat(&mut self, beat: Heartbeat) {
        self.last = beat.at;
        self.restarted = false;
    }

    pub fn poll(&mut self) -> WatchdogAction {
        if self.restarted {
            return WatchdogAction::None;
        }
        let silence = self.last.elapsed();
        if silence > self.interval * self.misses_before_restart {
            self.restarted = true;
            return WatchdogAction::Restart;
        }
        WatchdogAction::None
    }
}
```

Tes pertama memakai `advance` 3 detik lalu 2 detik: total 5 detik > 3 × 1 detik, jadi
`Restart`. Pastikan `interval * misses_before_restart` dihitung dengan `Duration * u32`.

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-supervisor
```

- [ ] **Langkah 5: Sambungkan ke supervisor**

Supervisor memanggil `poll()` setiap 500 ms; `Restart` memanggil `VmmControl::resume` bila
guest sedang doze, atau restart proses bila tidak.

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-supervisor
git commit -m "feat(supervisor): add the guest watchdog"
```

---

### Tugas 9 — CLI: perintah inti dan `--json`

**Berkas:**
- Buat: `crates/serapis-cli/Cargo.toml`
- Buat: `crates/serapis-cli/src/main.rs`
- Buat: `crates/serapis-cli/src/exit.rs`
- Buat: `crates/serapis-cli/tests/parse.rs`

Permukaan perintah mengikuti [CLI](../reference/cli.md) apa adanya. Jangan menambah perintah
yang tidak ada di sana tanpa memperbarui dokumen itu lebih dulu.

- [ ] **Langkah 1: Tulis tes pengurai**

```rust
use clap::Parser;
use serapis_cli::cli::{Cli, Command};

#[test]
fn the_cli_definition_is_internally_consistent() {
    use clap::CommandFactory;
    Cli::command().debug_assert();
}

#[test]
fn app_install_accepts_reinstall_without_a_ui() {
    let cli = Cli::try_parse_from([
        "serapis", "app", "install", "telegram.apk", "--reinstall", "--json",
    ])
    .unwrap();

    match cli.command {
        Command::App { command } => {
            assert!(cli.json);
            assert!(matches!(command, serapis_cli::cli::AppCommand::Install { .. }));
        }
        _ => panic!("perintah yang diharapkan: app install"),
    }
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-cli
```

- [ ] **Langkah 3: Tulis permukaan CLI**

`crates/serapis-cli/src/cli.rs`:

```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "serapis", version, about = "Jalankan APK sebagai aplikasi desktop")]
pub struct Cli {
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, global = true, default_value = "phone")]
    pub profile: String,
    #[arg(long, global = true)]
    pub data_dir: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Init {
        #[arg(long)]
        force: bool,
    },
    Status,
    Session {
        #[command(subcommand)]
        command: Lifecycle,
    },
    Container {
        #[command(subcommand)]
        command: Lifecycle,
    },
    App {
        #[command(subcommand)]
        command: AppCommand,
    },
    Log {
        #[arg(long)]
        follow: bool,
        #[arg(long, default_value = "info")]
        level: String,
    },
    Prop {
        keys: Vec<String>,
    },
    Image {
        #[command(subcommand)]
        command: ImageCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum Lifecycle {
    Start,
    Stop,
    Restart,
}

#[derive(Debug, Subcommand)]
pub enum AppCommand {
    List,
    Install {
        apk: PathBuf,
        #[arg(long)]
        reinstall: bool,
    },
    Uninstall { package: String },
    Launch {
        package: String,
        #[arg(long)]
        wait_ready: bool,
    },
    Stop { package: String },
    Shot {
        package: String,
        #[arg(short, long)]
        output: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
pub enum ImageCommand {
    List,
    Verify,
    Prune,
}
```

- [ ] **Langkah 4: Tulis pemetaan kode keluar**

`crates/serapis-cli/src/exit.rs`:

```rust
/// Kode keluar yang stabil; skrip bergantung padanya (docs/reference/cli.md §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Exit {
    Ok = 0,
    General = 1,
    Usage = 2,
    Prerequisite = 3,
    GuestBoot = 4,
    Incompatible = 5,
}

impl Exit {
    pub fn code(self) -> u8 {
        self as u8
    }
}

impl From<serapis_core::error::AppError> for Exit {
    fn from(error: serapis_core::error::AppError) -> Self {
        use serapis_core::error::AppError;
        match error {
            AppError::Usage => Exit::Usage,
            AppError::Prerequisite => Exit::Prerequisite,
            AppError::GuestBoot => Exit::GuestBoot,
            AppError::Incompatible => Exit::Incompatible,
            _ => Exit::General,
        }
    }
}
```

- [ ] **Langkah 5: Jalankan tes dan bantuan**

```bash
cargo test -p serapis-cli
cargo run -p serapis-cli -- --help
```

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-cli
git commit -m "feat(cli): expose the documented command surface"
```

---

### Tugas 10 — Shell: jendela, surface, input

**Berkas:**
- Buat: `crates/serapis-shell/Cargo.toml`
- Buat: `crates/serapis-shell/src/main.rs`
- Buat: `crates/serapis-shell/src/window.rs`
- Buat: `docs/evidence/2026-12-01-m1-window-spike.md`
- Tulis: `docs/adr/0007-window-ownership.md` (ubah status menjadi Diterima)

- [ ] **Langkah 1: Spike kepemilikan jendela (3 hari)**

Jalankan dua percobaan, masing-masing satu hari, lalu ukur:

| Percobaan | Yang dikerjakan | Yang diukur |
|---|---|---|
| A. Reparenting | crosvm membuka jendela; Shell memanggil `SetParent` (Win32) / `XReparentWindow` (X11) | keyboard dan IME sampai ke guest; jendela ikut resize |
| C. Tekstur | ambil frame dari buffer bersama; unggah sebagai tekstur `egui` | latensi tambahan p95 |

Yang diharapkan dari A: paling sedikit satu kelas event keyboard **hilang** pada salah satu
OS, atau jendela tidak ikut resize. Bila A lolos tanpa kehilangan, hentikan percobaan C dan
pakai A.

- [ ] **Langkah 2: Tulis bukti spike**

`docs/evidence/2026-12-01-m1-window-spike.md` memuat: apa yang dicoba, apa yang gagal,
latensi terukur, dan pilihan. Tanpa berkas ini, ADR-0007 tidak boleh berubah status.

- [ ] **Langkah 3: Ubah ADR-0007 menjadi Diterima**

Tulis keputusan, alasan, dan konsekuensinya. Bila yang dipilih C, tambahkan biaya salinan ke
angka latensi dan perbarui §3.3 dokumen desain.

- [ ] **Langkah 4: Tulis jendela minimum**

`crates/serapis-shell/src/main.rs`:

```rust
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([420.0, 720.0])
            .with_min_inner_size([320.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Serapis",
        options,
        Box::new(|_cc| Ok(Box::<serapis_shell::App>::default())),
    )
}
```

- [ ] **Langkah 5: Petakan input**

| Input host | Event guest |
|---|---|
| klik kiri | `ACTION_DOWN` pointer 0 |
| lepas | `ACTION_UP` pointer 0 |
| gerak saat ditekan | `ACTION_MOVE` pointer 0 |
| scroll roda | `sendScroll` vertikal |
| ketik | `sendText` (bukan keycode per huruf) |

Tes unit: fungsi murni `fn map_pointer(pos: Pos2, rect: Rect) -> (u16, u16)` mengembalikan
koordinat dalam rentang layar guest untuk setiap sudut dan tengah. Kasus wajib: posisi di
luar `rect` ditolak, bukan dijepit diam-diam.

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-shell docs/evidence/2026-12-01-m1-window-spike.md docs/adr/0007-window-ownership.md
git commit -m "feat(shell): host the guest surface and map input"
```

---

### Tugas 11 — Audio, clipboard, dan file picker

**Berkas:**
- Ubah: `crates/serapis-supervisor/src/process.rs` (argumen perangkat)
- Buat: `crates/serapis-shell/src/clipboard.rs`
- Buat: `crates/serapis-supervisor/tests/devices.rs`

- [ ] **Langkah 1: Audio**

Backend audio sudah ada di crosvm di kedua OS (Linux: CRAS/file, Windows: `win_audio`
lewat `--virtio-snd backend=winaudio` — bukan `--sound`, yang merupakan soket server VioS,
dan bukan `--audio`, yang tidak ada). Yang perlu dilakukan hanya meneruskan argumen dan
menyediakan sink `null` untuk CI.

Tes: `LaunchSpec::audio(AudioMode::Null)` menghasilkan `--virtio-snd backend=null`, dan
`AudioMode::Default` menghasilkan backend bawaan per OS (`winaudio` di Windows; opsi Linux
diverifikasi pada Tugas 1–2 M0).

- [ ] **Langkah 2: Sinkronisasi clipboard**

Aturan: sinkronisasi **default mati**. Pengguna menyalakannya di pengaturan. Ini mengikuti
`--no-clipboard-autosync` scrcpy dan mencegah isi clipboard host terkirim ke aplikasi yang
tidak diminta.

Tes: `ClipboardSync::default()` bernilai `false`; `set(true)` mengirim satu RPC
`set_clipboard_sync`, bukan satu per perubahan.

- [ ] **Langkah 3: File picker**

File picker host memakai `rfd`. Di Linux, berkas yang dipilih dibuka lewat `virtio-fs`
(`--shared-dir`) **read-only** kecuali pengguna memilih "izinkan tulis". Pada pin crosvm
`80376d9`, `--shared-dir` tidak ada di Windows (`cfg(android, linux)`), sehingga jalur
Windows memakai mekanisme alternatif sesuai keputusan prasyarat M1 (mis. transfer lewat
`hvc`/RPC atau server 9p/MTP) sebelum langkah ini dikerjakan. Tes: jalur dengan `..`
ditolak sebelum RPC dikirim.

- [ ] **Langkah 4: Uji manual di dua OS**

| Uji | Kriteria |
|---|---|
| Putar klip 10 detik | suara keluar, tidak putus |
| Cabut headphone saat memutar | tidak crash, pindah perangkat |
| Salin teks di host | tidak masuk guest selama sinkronisasi mati |
| Pilih berkas 1 GB | guest membacanya tanpa menyalin ke disk guest |

- [ ] **Langkah 5: Commit**

```bash
git add crates/
git commit -m "feat: wire audio, clipboard and file sharing"
```

---

### Tugas 12 — Jembatan developer

**Berkas:**
- Buat: `crates/serapis-supervisor/src/devbridge.rs`
- Buat: `crates/serapis-supervisor/tests/devbridge.rs`
- Ubah: `docs/reference/cli.md` bila ada subperintah baru (seharusnya tidak ada)

ADR-0003 menetapkan `adb` memakai loopback jaringan guest (diputuskan di ADR jaringan
Tugas 4 M0 — bukan `--net slirp` karena flag itu tidak ada di `80376d9`), tanpa vsock
dan tanpa snapshot. Yang dibangun di sini adalah **manajemen koneksi**, bukan
protokol baru: supervisor yang membuka, memantau, dan menutup sesi `adb`.

- [ ] **Langkah 1: Tulis tes penjadwalan ulang**

```rust
use std::time::Duration;

use serapis_supervisor::devbridge::{BridgeAction, DevBridge};

#[test]
fn a_dropped_connection_is_reconnected_at_most_three_times() {
    let mut bridge = DevBridge::new(6520, Duration::from_millis(0), 3);

    assert_eq!(bridge.on_disconnect(), BridgeAction::Reconnect { attempt: 1 });
    assert_eq!(bridge.on_disconnect(), BridgeAction::Reconnect { attempt: 2 });
    assert_eq!(bridge.on_disconnect(), BridgeAction::Reconnect { attempt: 3 });
    assert_eq!(bridge.on_disconnect(), BridgeAction::GiveUp);
}

#[test]
fn a_successful_connection_resets_the_counter() {
    let mut bridge = DevBridge::new(6520, Duration::from_millis(0), 3);
    bridge.on_disconnect();
    bridge.on_disconnect();
    bridge.on_connect();

    assert_eq!(bridge.on_disconnect(), BridgeAction::Reconnect { attempt: 1 });
}
```

- [ ] **Langkah 2: Jalankan dan pastikan gagal**

```bash
cargo test -p serapis-supervisor devbridge
```

- [ ] **Langkah 3: Tulis manajer koneksi**

`crates/serapis-supervisor/src/devbridge.rs` — tanpa dependensi baru; ia hanya memutuskan
**kapan** menjalankan `adb connect`, bukan menjalankan `adb` itu sendiri. Eksekusi perintah
ada di supervisor, di belakang `trait AdbRunner`, supaya tes tidak butuh `adb` terpasang.

```rust
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeAction {
    Reconnect { attempt: u8 },
    GiveUp,
}

#[derive(Debug)]
pub struct DevBridge {
    port: u16,
    backoff: Duration,
    max_attempts: u8,
    attempts: u8,
}

impl DevBridge {
    pub fn new(port: u16, backoff: Duration, max_attempts: u8) -> Self {
        Self { port, backoff, max_attempts, attempts: 0 }
    }

    pub fn endpoint(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    pub fn backoff(&self) -> Duration {
        self.backoff * u32::from(self.attempts.max(1))
    }

    pub fn on_connect(&mut self) {
        self.attempts = 0;
    }

    pub fn on_disconnect(&mut self) -> BridgeAction {
        if self.attempts >= self.max_attempts {
            return BridgeAction::GiveUp;
        }
        self.attempts += 1;
        BridgeAction::Reconnect { attempt: self.attempts }
    }
}
```

- [ ] **Langkah 4: Jalankan tes**

```bash
cargo test -p serapis-supervisor
```

- [ ] **Langkah 5: Uji dengan `adb` nyata**

```bash
cargo run -p serapis-cli -- session start
adb connect 127.0.0.1:6520
adb -s 127.0.0.1:6520 install -r app-release.apk
cargo run -p serapis-cli -- app list --json
```

Yang diharapkan: paket muncul di daftar tanpa me-restart sesi. Bila `adb connect` gagal,
kembali ke temuan Tugas 4 M0 — jangan menambal jalur ini dengan vsock.

- [ ] **Langkah 6: Commit**

```bash
git add crates/serapis-supervisor docs/reference/cli.md
git commit -m "feat(supervisor): manage the adb developer bridge"
```

---

### Tugas 13 — CI L1/L2 dan nightly L3

**Berkas:**
- Ubah: `.github/workflows/ci.yml`
- Buat: `.github/workflows/nightly.yml`
- Buat: `docs/evidence/README.md` (bila belum ada)

Tiga tingkat, sesuai dokumen desain §5. Yang bisa dijalankan tanpa hypervisor **wajib**
berjalan di setiap PR; yang butuh VM berjalan malam.

| Tingkat | Isi | Pemicu | Batas waktu |
|---|---|---|---|
| L1 | `fmt`, `clippy`, `test` untuk crate tanpa VM | setiap PR | 10 menit |
| L2 | tes kontrak: codec, profil, CLI, state machine, parsing | setiap PR | 10 menit |
| L3 | boot VM nyata + `launchApp` + `screencap` | nightly + label `vm-test` | 30 menit |

- [ ] **Langkah 1: Tambahkan pekerjaan kontrak ke `ci.yml`**

Tambahkan pekerjaan yang menjalankan tes kontrak secara eksplisit, sehingga kegagalan
menyebut kontrak yang dilanggar:

```yaml
  contract:
    name: kontrak
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup show
      - uses: Swatinem/rust-cache@v2
      - name: Kontrak protokol dan profil
        run: |
          cargo test -p serapis-agent-protocol
          cargo test -p serapis-core
          cargo test -p serapis-provision
          cargo test -p serapis-cli
      - name: Dokumentasi
        run: python -m tools.check_docs
```

- [ ] **Langkah 2: Tulis `nightly.yml`**

```yaml
name: nightly

on:
  schedule:
    - cron: "0 18 * * *"
  workflow_dispatch:

permissions:
  contents: read

jobs:
  vm:
    name: L3 / VM
    runs-on: [self-hosted, linux, kvm]
    timeout-minutes: 30
    steps:
      - uses: actions/checkout@v4
      - run: rustup show
      - name: Boot dan uji
        run: cargo xtask vm-test
      - name: Unggah bukti
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: vm-evidence
          path: run/evidence/
          retention-days: 7
```

Runner `self-hosted` dengan label `kvm` sengaja dipilih: GitHub-hosted runner tidak punya
`/dev/kvm`, dan menulis uji yang tidak pernah berjalan lebih buruk daripada tidak menulisnya.

- [ ] **Langkah 3: Tambahkan `xtask vm-test`**

`xtask/src/main.rs` mendapat subperintah yang menjalankan: `serapis init --json`,
`serapis session start --json`, `serapis app launch org.example --json`,
`serapis app shot org.example --output run/evidence/shot.png`. Setiap langkah menulis JSON
ke `run/evidence/`. Tes ini **tidak** memakai `screencap` mentah, supaya jalur CLI ikut diuji.

- [ ] **Langkah 4: Buktikan PR merah saat kontrak berubah**

Ubah sementara nama metode di `Method` (misalnya `LaunchApp` menjadi `LaunchAppX`), jalankan
PR, pastikan pekerjaan `kontrak` merah, lalu kembalikan. Catat tautan run merah itu di
`docs/evidence/2026-12-01-m1-ci.md`. Tanpa bukti ini, CI hanya dekorasi.

- [ ] **Langkah 5: Commit**

```bash
git add .github/workflows xtask crates docs/evidence
git commit -m "ci: split contract tests from nightly VM tests"
```

---

### Tugas 14 — Uji penerimaan dan penutupan M1

**Berkas:**
- Buat: `docs/evidence/2026-12-01-m1-acceptance.md`
- Ubah: `docs/plans/README.md` (status M1)
- Ubah: `docs/design/2026-12-01-serapis-design.md` (status)

Uji penerimaan dijalankan **dua kali**, sekali per OS, pada mesin bersih tanpa Android SDK.

| # | Langkah | Kriteria lulus |
|---|---|---|
| 1 | Pasang Serapis dari arsip rilis | tidak ada langkah manual di luar menjalankan installer |
| 2 | `serapis init` | image terunduh, SHA-256 cocok, exit 0 |
| 3 | `serapis session start` | jendela terbuka, home screen terlihat < 15 s (definisi selesai dokumen desain §2) |
| 4 | `serapis app install <apk>` | paket muncul di `app list --json` |
| 5 | `serapis app launch <pkg>` | aplikasi tampil di jendela |
| 6 | Putar audio 10 detik | suara keluar tanpa putus |
| 7 | `serapis app shot <pkg> -o shot.png` | PNG valid, > 100 KB |
| 8 | `serapis session stop` | proses crosvm hilang dari daftar proses |
| 9 | Matikan host paksa saat sesi hidup | `serapis status --json` melaporkan pemulihan, bukan crash |

- [ ] **Langkah 1: Jalankan tabel di atas di Linux dan Windows**

Catat hasil per baris; jangan menulis "lulus" tanpa kolom bukti.

- [ ] **Langkah 2: Tulis berkas penerimaan**

```markdown
# Penerimaan M1

| # | Linux | Windows | Bukti |
|---|---|---|---|
| 1 | | | |
| ... | | | |

| Butir | Nilai |
|---|---|
| commit crosvm | |
| build ID image | |
| waktu sampai jendela terbuka | |
| fps saat `launchApp` | |
| latensi p95 input→frame | |
```

- [ ] **Langkah 3: Perbarui status**

Ubah status M1 di `docs/plans/README.md` menjadi **Selesai** atau **Gagal — <ringkas>`, dan
naikkan versi dokumen desain bila ada keputusan yang berubah. Segala kegagalan yang diterima
ditulis sebagai keterbatasan di dokumen desain §10, bukan dihilangkan.

- [ ] **Langkah 4: Jalankan pemeriksaan penuh dan commit**

```bash
cargo xtask ci
git add docs/
git commit -m "docs(m1): record the single-window acceptance run"
```

---

## 5. Gerbang keluar M1

M1 ditutup hanya bila semua baris ini benar. Angka ditulis sebelum diukur.

| Gate | Syarat | Cara ukur |
|---|---|---|
| Satu jendela | home screen terlihat < 15 s setelah `session start` | stopwatch + rekaman layar |
| Instal APK | `app install` berhasil tanpa reboot | `app list --json` |
| Peluncuran | `app launch` menampilkan aplikasi | `app shot` dibandingkan dengan tangkapan emulator |
| Audio | klip 10 detik utuh | rekaman loopback host |
| Input | p95 input→frame ≤ 100 ms | `tools/m0/latency.py` + pengukuran host |
| Stabilitas | 2 jam pemakaian tanpa restart paksa | log supervisor, hitungan restart |
| Dua OS | kedua kolom tabel penerimaan terisi | berkas penerimaan |

## 6. Riwayat revisi rencana

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Versi awal | ditulis bersama scaffold workspace |
| 2026-12-01 | Prasyarat + Tugas 11 & 12 diselaraskan dengan temuan pin crosvm `80376d9` (`--virtio-snd`, `--shared-dir` Linux-only, tanpa `--net slirp`) | hasil `run --help` Windows dan uji parser pada binary pin |

Rencana ini direvisi setelah gate M0 diputuskan. Revisi dicatat di tabel ini sebelum
pekerjaan dimulai, bukan sesudahnya.
