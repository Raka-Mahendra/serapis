# Host Linux untuk M0

Tugas 1–8 M0 hanya berjalan di Linux: membangun crosvm, menjalankan Cuttlefish, dan mengukur
gfxstream di KVM. Berkas ini menjelaskan host seperti apa yang dibutuhkan, cara memeriksanya,
dan cara memindahkan pekerjaan ke sana.

Berkas ini bukan rencana milestone. Rencana tetap di
[2026-12-01-m0-feasibility.md](2026-12-01-m0-feasibility.md); dokumen ini hanya menjawab
"mesinnya harus seperti apa".

## 1. Kriteria minimum

| Syarat | Periksa | Bila gagal |
|---|---|---|
| x86_64 | `uname -m` | M0 dan v1 tidak mendukung arsitektur lain |
| `/dev/kvm` bisa dibaca-tulis | `test -r /dev/kvm && test -w /dev/kvm && echo ok` | aktifkan VT-x/AMD-V; bila ini VM, aktifkan nested virtualization |
| RAM ≥ 16 GB | `free -g` | turunkan `--mem` guest ke 2048 dan catat sebagai keterbatasan |
| Disk bebas ≥ 60 GB | `df -h .` | pindahkan `run/` ke disk lain |
| `git`, `curl`, `python3` | `--version` masing-masing | pasang lewat paket distro |
| `adb` | `adb version` | paket `adb` (Debian/Ubuntu) atau `android-tools` (Fedora/Arch) |
| Desktop dengan GPU untuk Tugas 8 | sesi grafis aktif | host tanpa GPU tetap bisa Tugas 2–7, tetapi **tidak** membuktikan gfxstream |

Baris terakhir adalah turunan, bukan kutipan: Tugas 8 mengukur fps aplikasi GLES dan
membuktikan jendela tidak hitam, dan keduanya mustahil tanpa GPU dan display. Cloud VM tanpa
GPU karena itu hanya memindahkan sebagian M0, bukan seluruhnya.

## 2. Pilihan host

| Pilihan | Cocok untuk | Catatan |
|---|---|---|
| Laptop/desktop Linux fisik | seluruh M0 | paling sedikit kejutan; GPU dan display sudah ada |
| VM di atas hypervisor yang mendukung nested virtualization | Tugas 1–8 bila GPU diteruskan | periksa `/dev/kvm` **di dalam** VM, bukan di host |
| Cloud VM tanpa GPU | Tugas 2–7 saja | Tugas 8 dan 11 tidak bisa diselesaikan; jangan klaim gate dari sini |
| WSL2 | tidak dipakai | nested virtualization untuk WSL2 menuntut Windows 11; mesin saat ini Windows 10 |

Ketersediaan nested virtualization di penyedia cloud berubah dan **belum diverifikasi** untuk
proyek ini. Satu-satunya bukti yang berlaku adalah `/dev/kvm` bisa dibuka di dalam mesin yang
akan dipakai.

## 3. Bootstrap

```bash
git clone https://github.com/Raka-Mahendra/Serapis.git ~/serapis
cd ~/serapis
./tools/m0/preflight-linux.sh
```

Skrip itu tidak mengubah sistem. Ia mencetak `ok`, `GAGAL`, atau `catat` per syarat, lalu
mencetak perintah perbaikan untuk Debian/Ubuntu, Fedora, dan Arch. Ulangi sampai keluar 0.

Setelah itu:

```bash
cargo xtask ci
```

Yang diharapkan: `fmt`, `clippy`, tes, dan pemeriksaan dokumentasi semuanya lulus. Bila gagal
di sini, kegagalannya berasal dari scaffold atau toolchain, bukan dari M0 — perbaiki dulu.

## 4. Memindahkan pekerjaan

| Hal | Cara |
|---|---|
| Repositori | `git clone` di host Linux; jangan menyalin `target/` dari Windows |
| Image Cuttlefish | unduh langsung di host Linux dari <https://ci.android.com>; catat build ID |
| Berkas bukti | ditulis di host Linux, lalu di-commit dan di-push dari sana |
| Angka | hanya angka yang dihasilkan host ini yang boleh ditulis sebagai angka proyek |

Berkas besar tidak masuk git: `run/` sudah di-ignore, dan `*.img`, `*.qcow2`, `*.iso`, `*.log`
juga.

## 5. Urutan setelah host siap

1. `./tools/m0/preflight-linux.sh` keluar 0.
2. `cargo xtask ci` lulus.
3. Tugas 1: bekukan crosvm, rekam `crosvm run --help`, tulis `docs/reference/crosvm-flags.md`.
4. Tugas 2: baseline Cuttlefish; simpan satu baris argv crosvm yang terbukti boot.

Jangan mengerjakan Tugas 2 sebelum Tugas 1 selesai: tanpa SHA yang dibekukan, argv pembanding
tidak bisa dipertanggungjawabkan ke versi mana pun.

## 6. Riwayat

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Ditulis setelah pemeriksaan §0 gagal karena tidak ada host Linux |
