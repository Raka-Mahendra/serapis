# Referensi flag `crosvm` pada pin Serapis

**crosvm commit:** `80376d9fc557e3d6a43de84f43a93e49e535d5dd` (2026-11-30)
**Binary yang diukur:** `target/debug/crosvm.exe`, dibangun dari pohon itu dengan
`cargo +stable build --features whpx` (Rust 1.100.0). Bukan rilis resmi.
**Artefak mentah:** `run/crosvm-run-help.txt` (584 baris), `run/crosvm-version.txt`

Dokumen ini adalah **satu-satunya izin** untuk memakai sebuah flag di
`LaunchSpec::argv()`. Flag yang tidak tercantum di sini, atau tercantum sebagai
tidak ada, tidak boleh ditambahkan berdasarkan ingatan atau contoh lama.

## 1. Cara membaca tabel

| Kolom | Arti |
|---|---|
| **Bentuk** | Argumen seperti yang diterima binary, diverifikasi dengan menjalankannya |
| **Sumber** | `help` = teks `crosvm run --help`; `parser` = dijalankan dan lolos parsing; `kode` = berkas sumber |
| **Windows** | Hasil pada build Windows di atas |
| **Linux** | Status pada host Linux; `belum diverifikasi` berarti belum ada host |

`crosvm version` mengembalikan `crosvm 0.1.0`. **Tidak ada `--version`**; memakainya
menghasilkan `arg parsing failed: Unrecognized argument: --version` (kode keluar 35).

Koreksi penting: binary Windows **mempunyai subperintah `run`**. Subperintah
`run-mp`, `run-main`, dan `run-slirp` juga ada, tetapi `run` bukan eksklusif Linux.
`run-mp` adalah jalur broker multi-proses yang dipakai untuk menjalankan slirp
sebagai proses terpisah.

## 2. Flag yang dipakai Serapis

| Flag | Bentuk yang diterima | Sumber | Windows | Linux |
|---|---|---|---|---|
| kernel | **posisional**, argumen terakhir: `run <opsi> KERNEL` | help, parser | ada | ada (`cmdline.rs:1378`) |
| `--initrd` | `--initrd PATH`, `-i` | help, parser | ada | ada (`cmdline.rs:1348`) |
| `--block` | `--block path=PATH`, `-b` | help, parser | ada | ada (`cmdline.rs:913`) |
| `--params` | `--params "a b c"`, `-p`, boleh berulang | help, parser | ada | ada (`cmdline.rs:1582`) |
| `--mem` | `--mem size=N` (MiB) | help, parser | ada | ada (`cmdline.rs:1427`) |
| `--cpus` | `--cpus num-cores=N` | help, parser | ada | ada (`cmdline.rs:1061`) |
| `--serial` | `--serial hardware=virtio-console,num=N,name=TAG,type=file,path=PATH`, boleh berulang | help, parser | ada | ada (`cmdline.rs:1876`) |
| `--socket` | `--socket PATH`, `-s` | help, parser | ada | ada (`cmdline.rs:2016`) |
| `--gpu` | `--gpu backend=gfxstream` atau `backend=2d` | help, parser | ada | ada (`cmdline.rs:1284`) |
| `--virtio-snd` | `--virtio-snd backend=null` / `backend=winaudio` (Windows) / `backend=cras` (Linux) | help, parser, kode | ada (`winaudio` tidak ditulis di help) | ada (`cmdline.rs:2284`, belum diverifikasi) |

Bukti parser: argv lengkap dengan kelima console, serial 8250, `--block`,
`--mem size=3072`, `--cpus num-cores=4`, dan `--gpu backend=gfxstream` melewati
parsing dan berhenti di `exiting with error ...: no enabled hypervisor`
(WHPX belum aktif di mesin uji). Yang gagal sesudah parsing adalah hypervisor,
bukan argumen.

## 3. Flag yang **tidak** boleh dipakai

| Flag lama | Kenapa | Bukti |
|---|---|---|
| `--kernel PATH` | kernel adalah posisional; `--kernel` tidak dikenal | `cmdline.rs:1378`; parser menolak argumen tak dikenal |
| `--disk PATH`, `--rwdisk`, `--rwroot` | ditandai `(DEPRECATED): Use --block.` | `run --help` baris 151, 409, 390 |
| `--virtio-console PATH` | tidak ada flag ini sama sekali | `run --help` (0 kemunculan); `cmdline.rs:1876` |
| `--gpu gfxstream` | nilai telanjang bukan `key=value`; parser menuntut `backend=` | `run --help` baris 219 |
| `--net slirp` | `--net` hanya menerima `tap-name`, `tap-fd`, atau triplet `host-ip`/`netmask`/`mac`; dan flag ini `cfg(unix)` | `cmdline.rs:1528`; 0 kemunculan di `run --help` Windows |
| `--shared-dir` | `cfg(any(target_os = "android", target_os = "linux"))`; binary Windows menolaknya | `cmdline.rs:1883`, `1967`; parser: `Unrecognized argument: --shared-dir` |
| `--audio null` | tidak ada flag `--audio`; gunakan `--virtio-snd backend=null` | parser: `Unrecognized argument: --audio` |
| `--version` | tidak ada; versi lewat subperintah `version` | parser, kode keluar 35 |

## 4. Lima kanal `hvc0`–`hvc4`

`--serial` adalah satu-satunya jalan. Setiap kanal menjadi satu pasangan:

```text
--serial hardware=virtio-console,num=<N>,name=hvc<N-1>,type=file,path=<PATH>
```

| Klaim | Bukti | Status |
|---|---|---|
| `num` 1-based; guest memakai `hvc{num-1}` | `arch/src/serial.rs:214` (`format!("hvc{}", num - 1)`) | kode, belum di guest |
| `num=5` diterima | parser: argv dengan `num=5` berhenti di "no enabled hypervisor", bukan di argumen | terukur di Windows |
| `num=9` juga diterima | parser tidak membatasi; teks bantuan `num=(1,2,3,4)` hanya dokumentasi | terukur di Windows |
| `type=file` + `path=` bekerja lintas OS | `devices/src/serial_device.rs:273` (`open_file_or_duplicate`) | kode |

Konsekuensi untuk ADR-0004: mekanisme lima kanal **masih mungkin**, tetapi
`num` bukan bukti urutan `/dev/hvcN` di guest. Nomor device di guest ditentukan
oleh urutan port virtio-console saat driver mengenumerasi, bukan oleh `num`
sendiri. Tugas 6 harus mencocokkan `num` dengan `/dev/hvc*` di dalam guest
sebelum kanal itu dipakai untuk RPC.

Batas lain: `name=` hanya tag; jangan mengandalkannya sebagai nama device.

## 5. Temuan yang mengubah asumsi desain

| Asumsi | Kenyataan pada pin ini | Dampak |
|---|---|---|
| `--net slirp` memberi NAT | `--net` butuh TAP yang sudah dibuat (root/`CAP_NET_ADMIN`), dan tidak ada di Windows; slirp bawaan hanya Windows dan dijalankan sebagai proses `run-slirp` oleh broker | Kebijakan "slirp NAT" harus diputuskan di lapisan supervisor. `LaunchSpec` sengaja tidak mengirim `--net`. |
| `--sound` mengaktifkan virtio-snd | `--sound PATH` adalah **soket server VioS**; virtio-snd bawaan memakai `--virtio-snd` (`backend=null` dan di Windows `backend=winaudio` diterima parser meski help hanya menyebut `null,file,[cras]`) | Pakai `--virtio-snd` untuk audio bawaan (`win_audio` di Windows, CRAS/file di Linux), bukan `--sound` dan bukan `--audio`. Uji audio nyata di guest belum diverifikasi. |
| `--shared-dir` ada di semua OS | `cfg(android, linux)` saja | Tanpa virtio-fs di Windows, pembagian folder ke guest harus lewat mekanisme lain atau Windows menunggu backend lain. `validate()` menolak kombinasi ini secara eksplisit. |
| Windows memakai `run-mp` | `run` tersedia dan dipakai untuk M0 | Jalur Windows satu proses lebih sederhana; `run-mp` disimpan untuk slirp/broker. |

## 6. Perintah reproduksi

```powershell
$exe = 'C:\Users\rakamhndra\src\crosvm\target\debug\crosvm.exe'
& $exe version
& $exe run --help  > run\crosvm-run-help.txt
& $exe run-mp --help > run\crosvm-run-mp-help.txt
```

Uji parser tanpa hypervisor (kegagalan yang diharapkan: `no enabled hypervisor`):

```powershell
& $exe run --initrd initramfs.img --block path=super.img `
  --params 'console=hvc0' --mem size=3072 --cpus num-cores=4 `
  --serial hardware=virtio-console,num=1,name=hvc0,type=file,path=hvc0.log `
  --serial hardware=serial,type=file,path=serial.log `
  --socket crosvm.sock kernel
```

Pada host Linux, langkah yang sama harus diulang dengan binary hasil build Linux.
Selama itu belum ada, kolom Linux di §2 hanya bersandar pada sumber dan wajib
ditandai **belum diverifikasi** dalam laporan M0.

Uji konformitas otomatis (menjalankan binary, bukan menebak):

```bash
SERAPIS_CROSVM_BIN=~/src/crosvm/target/release/crosvm \
  cargo test -p serapis-hypervisor --test cli_conformance -- --ignored
```

Tes ini punya kontrol negatif di Windows: `--shared-dir` harus **ditolak** parser,
sehingga tes tidak bisa lulus hanya karena tidak memeriksa apa pun.

## 7. Riwayat

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Dibuat dari `run --help` Windows, `run --version` (tidak ada), dan uji parser tanpa hypervisor |
