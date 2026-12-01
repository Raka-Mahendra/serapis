# Changelog

Semua perubahan penting pada proyek ini dicatat di berkas ini.

Format mengikuti [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), dan proyek ini
mengikuti [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Selama tahap desain,
versi `0.x` menandai bahwa belum ada API yang stabil.

## [Unreleased]

Belum ada perubahan sejak 0.1.0.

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
