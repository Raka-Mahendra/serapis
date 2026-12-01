# M0 — prasyarat lingkungan

**Tanggal:** 2026-12-01
**Tujuan:** memutuskan apakah mesin yang tersedia memenuhi §0 rencana M0 **sebelum** tugas 1
dijalankan. Berkas ini ada karena §0 tidak menyebut berkas keluarannya; tanpa catatan,
pemeriksaan prasyarat menjadi percakapan, bukan bukti.

## 1. Identitas mesin Windows

| Butir | Nilai | Perintah |
|---|---|---|
| OS | Microsoft Windows 10 Pro, versi 22H2, build 19045.2965 | `Get-CimInstance Win32_OperatingSystem` |
| CPU | Intel Core i5-8350U, 4 inti / 8 thread, 1,70 GHz | `Get-CimInstance Win32_Processor` |
| RAM | 7,8 GB | idem |
| GPU | Intel UHD Graphics 620 (terintegrasi) | `Get-CimInstance Win32_VideoController` |
| Versi driver GPU | 31.0.101.2141, tertanggal 2026-03-30 | idem |
| Disk C: | 85,2 GB bebas dari 237,8 GB | `Get-PSDrive C` |
| Layar | 1536×864, satu monitor | `[System.Windows.Forms.Screen]::AllScreens` |

## 2. Tabel §0.2 — mesin Windows

| Syarat | Yang diukur | Status |
|---|---|---|
| Windows 11 22H2+ | Windows 10 Pro 22H2, build 19045.2965 | **GAGAL** — ini Windows 10, bukan Windows 11 |
| Windows Hypervisor Platform aktif | `HypervisorPresent = False`; layanan `HvHost` berstatus `Stopped`; `Get-WindowsOptionalFeature` menolak tanpa elevasi | **GAGAL** — belum aktif |
| Virtualisasi aktif di BIOS | `VirtualizationFirmwareEnabled = True`, `VMMonitorModeExtensions = True` | Lulus |
| Visual Studio Build Tools 2022 + beban C++ | Visual Studio 2022 Community dengan komponen `VC.Tools.x86.x64` | Lulus |
| LLVM (libclang) untuk `bindgen` | `clang` tidak ada di PATH; tidak ada di tiga lokasi pemasangan umum; `LIBCLANG_PATH` kosong | **GAGAL** |
| Ruang disk ≥ 40 GB | 85,2 GB bebas | Lulus |

Tambahan yang diukur karena dibutuhkan tugas berikutnya:

| Butir | Nilai | Status |
|---|---|---|
| `rustc` / `cargo` | 1.100.0 | Lulus |
| `python` | 3.15.2 | Lulus |
| `git` | 2.56.0.windows.4 | Lulus |
| `adb` | 1.0.41 | Lulus |
| Hak akses shell | bukan Administrator | Menghalangi aktivasi fitur dan pemasangan LLVM |

## 3. Tabel §0.1 — mesin Linux

| Syarat | Yang diukur | Status |
|---|---|---|
| Host Linux tersedia | Tidak ada. `wsl -l -v` mencetak bantuan, artinya tidak ada distro terpasang; `wsl --status` kosong | **GAGAL** |
| `/dev/kvm` | Tidak dapat diperiksa — tidak ada host Linux untuk memeriksanya | **TIDAK DIKETAHUI** |

Konsekuensi langsung: **delapan tugas pertama M0 (tugas 1–8) tidak bisa dijalankan di mesin
ini.** Tugas 1 membangun crosvm untuk Linux; tugas 2–8 menjalankan Cuttlefish, KVM, dan
gfxstream di Linux.

## 4. Putusan prasyarat

| Kolom | Putusan | Dasar |
|---|---|---|
| Linux | **Tidak bisa dimulai** | tidak ada host Linux, tidak ada WSL |
| Windows | **Tidak bisa dimulai** | WHPX belum aktif, LLVM belum ada, dan shell tidak berhak mengaktifkannya |

M0 **tidak dimulai** pada mesin ini sampai tiga hal berikut selesai. Ketiganya butuh
tindakan yang tidak boleh dilakukan agen tanpa persetujuan, karena mengubah sistem:

1. **Aktifkan Windows Hypervisor Platform.** Butuh shell Administrator dan satu kali reboot.
   Perintahnya `Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform -All`.
2. **Pasang LLVM** dan setel `LIBCLANG_PATH` ke folder `bin`-nya. Tanpa itu `bindgen` gagal
   saat crosvm dibangun.
3. **Sediakan host Linux** dengan `/dev/kvm` yang bisa dibaca-tulis. Mesin fisik, VM dengan
   nested virtualization, atau WSL2 dengan `nestedVirtualization=true`.

## 5. Catatan tentang Windows 10

Rencana §0.2 menuntut Windows 11 22H2+. Mesin ini Windows 10 22H2. Perbedaan itu bukan
detail administratif:

| Aspek | Dampak pada M0 |
|---|---|
| Windows Hypervisor Platform | API-nya ada di Windows 10 1803+, tetapi jalur yang diuji crosvm lebih sering di Windows 11 |
| Model driver grafis | driver Intel UHD 620 untuk Windows 10 sudah berhenti menerima fitur baru |
| Target rilis | dokumen desain menargetkan Windows 11; angka dari Windows 10 bukan angka target |

Karena itu, bila M0 Windows dijalankan di mesin ini, hasilnya harus ditandai **"diukur di
Windows 10, build 19045"** dan tidak boleh dipakai sebagai angka gate untuk Windows 11.
Mesin ini layak dipakai sebagai tempat mencoba lebih dulu, bukan sebagai dasar putusan.

## 6. Catatan jaringan: klon crosvm terputus

Klon penuh crosvm di mesin ini **gagal**, bukan karena konfigurasi:

```text
error: 24048 bytes of body are still expected
fetch-pack: unexpected disconnect while reading sideband packet
fatal: early EOF
fatal: fetch-pack: invalid index-pack output
```

| Butir | Nilai |
|---|---|
| Perintah | `git clone https://chromium.googlesource.com/chromiumos/platform/crosvm C:\Users\rakamhndra\src\crosvm` |
| Hasil | gagal; git menghapus direktori tujuan setelah gagal |
| SHA kandidat | `01cfef9141d94c35d2d529386242ab2f5638cccf` dari `git ls-remote ... HEAD` |
| Status SHA | **kandidat**, bukan pin. Pin sah hanya dari klon yang berhasil lalu dibangun |

Konsekuensi yang perlu diantisipasi sebelum Tugas 2: image AOSP berukuran beberapa gigabyte,
dan unduhan yang tidak tahan putus akan gagal dengan cara yang sama. Unduh image di host
Linux dengan alat yang bisa melanjutkan (`curl -C -` atau `wget -c`), dan catat build ID
hanya setelah unduhan selesai utuh.

Kegagalan ini tidak mengubah rencana: klon penuh tetap dilakukan di host Linux, karena di
sanalah crosvm dibangun.

## 7. Riwayat

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Pemeriksaan awal; tiga prasyarat gagal, M0 belum dimulai |
| 2026-12-01 | Klon crosvm terputus; SHA kandidat dicatat lewat `git ls-remote`, pin menunggu host Linux |
