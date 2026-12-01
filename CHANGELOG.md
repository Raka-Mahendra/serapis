# Changelog

Semua perubahan penting pada proyek ini dicatat di berkas ini.

Format mengikuti [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), dan proyek ini
mengikuti [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Selama tahap desain,
versi `0.x` menandai bahwa belum ada API yang stabil.

## [Unreleased]

### Added

- Rencana eksekusi di `docs/plans/`: indeks, aturan penutupan milestone, dan gate M0 yang
  ditulis sebelum pengukuran. M0 dan M1 lengkap sampai tingkat perintah; M2–M5 sebagai garis
  besar dengan gate.
- Kerangka workspace Rust: `crates/serapis-hypervisor` (`LaunchSpec`, invarian argv,
  klasifikasi hipotesis A/B/C/D, binary `serapis-m0`), `crates/serapis-agent-protocol`
  (codec bingkai `hvc`), dan `xtask` (`docs`, `fmt`, `ci`).
- [ADR-0006](docs/adr/0006-shell-egui.md): Shell memakai egui/`eframe`, bukan Tauri.
- [ADR-0007](docs/adr/0007-window-ownership.md): kepemilikan jendela guest, diputuskan lewat
  spike di M1 (status Diusulkan).
- `docs/evidence/README.md`: aturan bukti dan format berkas bukti.
- `.github/workflows/ci.yml`: `fmt`, `clippy -D warnings`, dan tes di Ubuntu dan Windows.
- `rust-toolchain.toml` (Rust 1.100.0) sebagai satu-satunya sumber versi toolchain.
- [Penutupan lima pertanyaan terbuka](docs/research/2026-12-01-open-questions.md): jawaban
  dengan mutu bukti terpisah untuk terverifikasi, turunan, perkiraan, dan belum ada bukti.
- Riset prior art sembilan proyek Android (`docs/research/2026-12-01-prior-art.md`):
  Cuttlefish, Waydroid, redroid, Anbox, Android Emulator, WSA, Android-x86, scrcpy, dan
  lisensi image AVD. Berisi daftar ambil 18 item dengan biaya, risiko, dan milestone.
- Kontrak referensi di `docs/reference/`: properti boot dan kanal `hvc`, permukaan CLI,
  kosakata API kontrol, serta image dan kanal distribusi.
- Profil perangkat di `profiles/`: `phone`, `tablet`, `desktop`, `snapshot`.
- [ADR-0004](docs/adr/0004-hvc-control-channel.md): kanal kontrol memakai virtio-console,
  bukan vsock.
- [ADR-0005](docs/adr/0005-snapshot-as-separate-mode.md): snapshot sebagai mode terpisah.
- Persyaratan turunan R14–R17.
- [ADR-0003](docs/adr/0003-developer-first.md): pengguna pertama adalah developer.
- Dokumen desain §9.10: definisi dan tiga opsi jalur BYO-Play.
- Keputusan: **BYO-Play tidak ada di v1** (murni bebas-Google); opsi skrip BYO-Play
  ditinjau setelah M5.

### Changed

- Audio Windows terverifikasi tersedia di dalam crosvm (`win_audio`, Windows Core Audio,
  termasuk capture), sehingga tidak ada backend audio yang perlu ditulis dan audio bisa
  masuk M1 di kedua OS.
- Dasar larangan redistribusi artefak CI AOSP dinyatakan ulang atas kewajiban GPL kernel,
  bukan atas ketentuan layanan yang belum terbukti.
- r8brain (DLL resampler audio) masuk matriks lisensi §9.1 untuk diaudit sebelum M5.
- Kanal kontrol host–guest pindah dari vsock ke `hvc3`; kendali VMM memakai `crosvm_control`.
  vsock mengandaikan `/dev/vhost-vsock` di host dan tidak tersedia di Windows.
- Snapshot keluar dari M1 dan dari jalur startup. Target "resume < 3 detik" diganti
  "cold boot < 15 detik" yang harus diukur.
- D8 diperjelas: image AOSP prebuilt hanya untuk pengembangan lokal, bukan distribusi.
- §9.9 ditetapkan — lisensi Apache-2.0, monetisasi gratis, pengguna pertama developer.
- M2 (Google layer) keluar dari jalur kritis; urutan eksekusi menjadi M0 → M1 → M3 → M4 → M5.
- M1 mendapat jembatan developer: `adb` lewat loopback, streaming `logcat`, reinstall cepat,
  dan CLI install/launch/screenshot.

## [0.1.0] - 2026-12-01

Rilis pertama — **dokumen desain**, bukan perangkat lunak. Belum ada aplikasi yang bisa
dijalankan; rilis ini menetapkan spesifikasi dan tata kelola proyek.

### Added

- Spesifikasi teknis lengkap (`docs/design/2026-12-01-serapis-design.md`):
  - arsitektur tiga proses dengan protokol sempit (Seksi 1)
  - roadmap M0–M5 dengan kriteria mati yang ditetapkan lebih dulu (Seksi 2)
  - state machine supervisor dan alur data (Seksi 3)
  - penanganan error dan observability (Seksi 4)
  - strategi tes enam lapis, tangga probe GPU, fault injection enam kategori (Seksi 5)
  - persyaratan turunan R1–R13 (Seksi 6, 9.8)
  - matriks lisensi, zona risiko, keputusan hukum L1–L8, distribusi, kebijakan update (Seksi 9)
- Identitas proyek: README, logo (lockup + symbol), palet `#FFFFFF` / `#3DDC84`.
- Atribusi CC BY 3.0 untuk kepala robot Android pada logo.
- Lisensi Apache-2.0 dan berkas NOTICE.
- Tata letak repositori standar: templat issue dan pull request, CODE_OF_CONDUCT,
  SECURITY, CONTRIBUTING, dan CHANGELOG.
- Catatan keputusan arsitektur (ADR) beserta indeksnya.
- `tools/check_docs` — memvalidasi tautan relatif, keberadaan aset, validitas SVG, dan
  encoding berkas. Dijalankan di CI pada setiap push dan pull request.

### Decisions

- Pendekatan C dipilih: satu VM ringan (crosvm + gfxstream) untuk Windows dan Linux,
  bukan reimplementasi framework.
- Lisensi Apache-2.0 dipilih di atas MIT dan GPL-3.0
  ([ADR-0002](docs/adr/0002-license-apache-2.0.md)).
- Logo memakai kepala robot Android di bawah CC BY 3.0, dengan atribusi dan batasan
  merek dagang yang dinyatakan eksplisit.

[Unreleased]: https://github.com/Raka-Mahendra/Serapis/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Raka-Mahendra/Serapis/releases/tag/v0.1.0
