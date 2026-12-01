# Kontrak properti boot

Berkas ini menetapkan antarmuka konfigurasi antara host dan guest yang **tidak boleh
berubah tanpa ADR baru**. Semua konfigurasi runtime masuk lewat properti boot, bukan lewat
menyunting image atau memanggil API internal Android.

Pola ini diambil dari redroid, yang menjadikan `androidboot.redroid_*` sebagai satu-satunya
antarmuka konfigurasi dan mendokumentasikan setiap parameter beserta nilai default-nya.

## 1. Properti `androidboot.serapis_*`

| Properti | Tipe | Default | Arti |
|---|---|---|---|
| `serapis_width` | int | 1080 | lebar permukaan logis, piksel |
| `serapis_height` | int | 2400 | tinggi permukaan logis, piksel |
| `serapis_dpi` | int | 440 | kerapatan logis |
| `serapis_refresh` | int | 60 | refresh rate yang dilaporkan ke SurfaceFlinger |
| `serapis_gpu_mode` | enum | `host` | `host` (gfxstream) · `guest` (SwiftShader) · `none` |
| `serapis_gpu_node` | path | — | simpul DRM host, hanya untuk diagnosis |
| `serapis_profile` | string | `phone` | nama profil dari `profiles/` |
| `serapis_share_mode` | enum | `picker` | `picker` (folder yang dipilih) · `none` |
| `serapis_adb` | enum | `loopback` | `loopback` · `off` — tidak ada nilai yang membuka ke jaringan |
| `serapis_net_mode` | enum | `slirp` | hanya `slirp` di v1 |
| `serapis_snapshot_ok` | bool | `false` | diisi host, dibaca guest untuk menolak operasi yang tidak kompatibel |

Aturan:

- Properti dibaca **sekali** saat boot. Tidak ada perubahan runtime; mengubah profil berarti
  reboot guest.
- Nilai yang tidak dikenal diabaikan, bukan menyebabkan boot gagal.
- `serapis_adb` tidak punya nilai `network`. Membuka adb ke jaringan adalah kesalahan
  konfigurasi yang tidak boleh bisa dicapai lewat berkas konfigurasi.
- `serapis_net_mode=slirp` adalah target kontrak; pada pin crosvm `80376d9`, `slirp`
  bawaan hanya ada di Windows (`run-slirp`), sedangkan `--net` Linux hanya menerima
  TAP/host-ip (lihat [referensi flag](crosvm-flags.md) §5). Perubahan kontrak ini jika
  Linux memilih mekanisme lain memerlukan ADR baru.

## 2. Pemetaan grafis

Agar guest memilih jalur GLES dan composer yang benar, properti hardware berikut harus
diisi konsisten dengan `serapis_gpu_mode`. Nilai ini berasal dari `ConfigureGraphics()` pada
`crosvm_manager.cpp` Cuttlefish; **belum diverifikasi** untuk kombinasi crosvm + WHPX.

| Properti | `gpu_mode=host` | `gpu_mode=guest` |
|---|---|---|
| `androidboot.hardware.gltransport` | `virtio-gpu-pci` | `virtio-gpu-pci` |
| `androidboot.hardware.egl` | `emulation` | `swiftshader` |
| `androidboot.hardware.hwcomposer` | `ranchu` | `ranchu` |
| `androidboot.hardware.gralloc` | `minigbm` | `minigbm` |

Bila `serapis_gpu_mode=none`, guest boot tanpa SurfaceFlinger dan hanya berguna untuk tes
headless.

## 3. Kanal virtio-console

Kanal kontrol memakai virtio-console yang dimultipleks, bukan vsock
([ADR-0004](../adr/0004-hvc-control-channel.md)). Nomor kanal adalah kontrak publik.

| Perangkat guest | Nama | Isi | Framing |
|---|---|---|---|
| `hvc0` | kernel log | output `dmesg` | baris bebas |
| `hvc1` | konsol darurat | shell serial saat init gagal | baris bebas |
| `hvc2` | logcat | `logcat -v threadtime` | baris bebas |
| `hvc3` | RPC agent | permintaan/balasan berskema | panjang + checksum |
| `hvc4` | event | boot selesai, app start/stop, fokus | baris JSON |

Kanal `hvc0`–`hvc2` adalah stream teks tanpa jaminan batas pesan; host tidak boleh
mengasumsikan satu baris = satu record utuh pada kanal `hvc3`.

## 4. Urutan boot yang diharapkan host

```
1. guest menulis "serapis: agent listening" pada hvc3
2. host mengirim RPC `getStatus` dan menunggu balasan < 2 s
3. host menunggu event `boot_completed` pada hvc4
4. host menandai READY dan menampilkan jendela
```

Jika langkah 2 gagal tiga kali berturut-turut, supervisor menganggap agent tidak hidup dan
menampilkan kegagalan, bukan menunggu tanpa batas.

## 5. Sumber

- redroid `README.md`, tabel parameter `androidboot.redroid_*` —
  <https://github.com/remote-android/redroid-doc/blob/master/README.md>
- Cuttlefish `crosvm_manager.cpp`, fungsi `ConfigureGraphics()` —
  <https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/libs/vm_manager/crosvm_manager.cpp>
- Cuttlefish, pemetaan kanal `hvc` — dokumentasi perangkat virtual, kanal konsol
