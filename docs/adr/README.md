# Architecture Decision Records

Keputusan yang memengaruhi arsitektur, lisensi, atau proses proyek dicatat di sini sebagai
ADR — catatan pendek dan permanen yang menjelaskan **mengapa** sesuatu diputuskan, bukan
hanya apa yang diputuskan.

Dokumen desain menjawab "bagaimana sistem bekerja". ADR menjawab "mengapa bukan cara lain".

## Indeks

| # | Judul | Status |
|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Mencatat keputusan arsitektur | Diterima |
| [0002](0002-license-apache-2.0.md) | Lisensi Apache-2.0 | Diterima |
| [0003](0003-developer-first.md) | Pengguna pertama: developer | Diterima |
| [0004](0004-hvc-control-channel.md) | Kanal kontrol memakai virtio-console, bukan vsock | Diterima |
| [0005](0005-snapshot-as-separate-mode.md) | Snapshot sebagai mode terpisah | Diterima |
| [0006](0006-shell-egui.md) | Shell memakai egui, bukan Tauri | Diterima |
| [0007](0007-window-ownership.md) | Kepemilikan jendela guest | Diusulkan — diputuskan di M1 |
| [0008](0008-network-mechanism.md) | Mekanisme jaringan user-mode v1 | Diusulkan — ditinjau sebelum ubah `LaunchSpec` |

## Membuat ADR baru

1. Salin struktur dari ADR terakhir, nomor berikutnya.
2. Isi bagian: **Konteks**, **Keputusan**, **Konsekuensi**.
3. Status: `Diusulkan` → `Diterima` atau `Ditolak`. ADR yang sudah diterima tidak dihapus;
   kalau berubah, buat ADR baru yang menggantikannya.
4. Tambahkan baris ke tabel di atas.
5. Sertakan di pull request yang sama dengan perubahan yang didukungnya.
