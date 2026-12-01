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

Pada pemeriksaan awal, tidak ada host Linux maupun WSL yang terpasang. Setelah itu,
disiapkan VM Linux lokal `serapis-m0-linux` di VirtualBox 7.2.22r175245 dengan nested
virtualization (`--nested-hw-virt on`, `--paravirtprovider kvm`, NAT SSH `127.0.0.1:2222`).

| Syarat | Yang diukur | Status |
|---|---|---|
| OS & kernel | Ubuntu 24.04.5 LTS (`6.8.0-147-generic` `x86_64`) | Lulus |
| CPU | Intel Core i5-8350U, 4 vCPU, `vmx` aktif di dalam VM | Lulus |
| `/dev/kvm` | `crw-rw---- root kvm`; `test -r /dev/kvm && test -w /dev/kvm` -> `ok` | Lulus |
| RAM | 3,8 GiB terlihat (`4096 MB` dialokasikan) + 4,0 GiB `/swapfile` | **Catatan** — < 16 GB; `--mem` guest diturunkan ke `2048` |
| Ruang disk | 65 GB bebas di `/home/serapis/serapis` (VDI 80 GB) | Lulus |
| Perkakas | `git 2.43.0`, `curl 8.5.0`, `python3 3.12.3`, `cargo 1.100.0`, `adb 1.0.41`, `socat`, `xdotool`, `import`, `clang 18` | Lulus |
| GPU / Display di VM | `InnoTek Systemberatung GmbH VirtualBox Graphics Adapter`; `/dev/dri/card0` saja (tanpa `renderD128`) | **Terbatas** — tidak ada passthrough Vulkan Intel UHD 620 untuk Tugas 8 |

Bukti: `bash ./tools/m0/preflight-linux.sh` keluar `0` ("Host siap untuk M0 Tugas 1") dan
`cargo xtask ci` keluar `0` di dalam VM `serapis-m0-linux`.

## 4. Putusan prasyarat

| Kolom | Putusan | Dasar |
|---|---|---|
| Linux | **Lulus bersyarat (Tugas 1–7 siap; Tugas 8 terbatas)** | VM `serapis-m0-linux` memenuhi `/dev/kvm`, disk, dan perkakas; RAM dibatasi `--mem 2048` dan tidak ada passthrough GPU untuk Vulkan `gfxstream` |
| Windows | **Tidak bisa dimulai (eksekusi WHPX)** | build dasar `crosvm.exe` sudah ada, tetapi WHPX belum aktif dan shell tidak berhak mengaktifkannya |

M0 Linux sudah dimulai melalui VM `serapis-m0-linux`. Untuk eksekusi Windows WHPX (Tugas 10–11)
dan pengukuran GPU host Linux penuh (Tugas 8), dua syarat berikut tetap terbuka:

1. **Aktifkan Windows Hypervisor Platform.** Butuh shell Administrator dan satu kali reboot.
   Perintahnya `Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform -All`.
2. **Pasang LLVM** bila kelak membangun crate ber-`bindgen` di Windows (`LIBCLANG_PATH` ke folder `bin`-nya).
3. **Host Linux dengan GPU Vulkan (untuk Tugas 8 penuh)** apabila VM VirtualBox tidak meneruskan
   akselerasi GPU host ke `/dev/dri/renderD128`.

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

## 6. Klon crosvm: URL mati, mirror, dan pin

### 6.1 Kegagalan pertama

```text
error: 24048 bytes of body are still expected
fetch-pack: unexpected disconnect while reading sideband packet
fatal: early EOF
fatal: fetch-pack: invalid index-pack output
```

Git menghapus direktori tujuan setelah gagal. Kegagalan ini bukan konfigurasi, melainkan
koneksi yang terputus di akhir unduhan.

### 6.2 URL di rencana menunjuk mirror yang sudah mati

Pemeriksaan ref remote menjelaskan mengapa klon berikutnya menghasilkan pohon yang salah:

| Ref di `chromium.googlesource.com/chromiumos/platform/crosvm` | Nilai | Keterangan |
|---|---|---|
| `HEAD` (symref) | `refs/heads/chromeos` | bukan `main` |
| `refs/heads/chromeos` | `01cfef9141d94c35d2d529386242ab2f5638cccf` | masih diperbarui |
| `refs/heads/main` | `ed7d455a4364671d8dfaf2d3e65d25128861f650` | **beku 2022-07-14**, "Switch main crosvm repo" |

`git clone --branch main` dari URL itu karena itu menghasilkan pohon 2022 tanpa `gfxstream`
maupun `whpx`. URL yang benar adalah `chromium.googlesource.com/crosvm/crosvm`, yang
`HEAD`-nya menunjuk `refs/heads/main` dan sama dengan `github.com/google/crosvm`.

### 6.3 Klon yang berhasil

| Butir | Nilai |
|---|---|
| Perintah | `git -c http.version=HTTP/1.1 clone --depth 1 --single-branch --branch main https://github.com/google/crosvm C:\Users\rakamhndra\src\crosvm` |
| Commit | `80376d9fc557e3d6a43de84f43a93e49e535d5dd` |
| Tanggal commit | 2026-11-30 18:25:39 -0800 |
| Ukuran | 19,4 MB (shallow) |
| `rust-toolchain` | 1.88.0 |
| Status pin | **pin kerja** — berlaku setelah binary berhasil dibangun dari pohon ini |

Tiga perubahan dari percobaan pertama: URL yang benar, `--depth 1` agar unduhan pendek, dan
`http.version=HTTP/1.1` untuk menghindari gangguan HTTP/2 di jalur ini.

### 6.4 LLVM tidak dibutuhkan untuk binary crosvm

Catatan prasyarat sebelumnya menyebut LLVM untuk `bindgen`. Pemeriksaan pohon menunjukkan:

| Bukti | Arti |
|---|---|
| `crosvm_control/build.rs` memakai `cbindgen`, bukan `bindgen` | tidak perlu libclang untuk crate itu |
| `bindgen` hanya muncul di `crosvm_control/Cargo.toml` dan `media/ffmpeg/Cargo.toml` | keduanya bukan dependensi binary `crosvm` |
| `crosvm_control` ada di `[workspace.dependencies]`, tidak dipakai `src/` | `cargo build --bin crosvm` tidak menariknya |

Karena itu `--features whpx` bisa dicoba tanpa LLVM. Bila kelak `crosvm_control` dibangun,
libclang tersedia tanpa Administrator lewat `pip install --user libclang`
(`...\site-packages\clang\native\libclang.dll`), lalu setel `LIBCLANG_PATH` ke folder itu.

### 6.5 Konsekuensi untuk Tugas 2

Image AOSP berukuran beberapa gigabyte. Unduhan yang tidak tahan putus akan gagal dengan cara
yang sama seperti klon pertama. Unduh dengan alat yang bisa melanjutkan (`curl -C -` atau
`wget -c`), dan catat build ID hanya setelah unduhan selesai utuh.

## 7. Riwayat

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Pemeriksaan awal; tiga prasyarat gagal, M0 belum dimulai |
| 2026-12-01 | Klon crosvm terputus; SHA kandidat dicatat lewat `git ls-remote`, pin menunggu host Linux |
| 2026-12-01 | URL lama terbukti mirror mati; klon ulang dari `crosvm/crosvm` berhasil di `80376d9`; LLVM tidak diperlukan untuk binary crosvm |
