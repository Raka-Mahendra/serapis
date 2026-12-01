# Kebijakan Keamanan

## Versi yang didukung

Belum ada rilis. Proyek ini berada di tahap desain, sehingga belum ada permukaan serang
yang dapat dieksploitasi. Kebijakan ini mulai berlaku saat M1 menghasilkan build pertama.

| Versi | Didukung |
|---|---|
| (belum ada rilis) | — |

## Melaporkan kerentanan

**Jangan** membuka issue publik untuk masalah keamanan.

Gunakan [GitHub Security Advisory](https://github.com/Raka-Mahendra/Serapis/security/advisories/new)
— pelaporan privat, hanya terlihat oleh maintainer. Kalau itu tidak memungkinkan, hubungi
maintainer langsung lewat GitHub ([@Raka-Mahendra](https://github.com/Raka-Mahendra)).

Sertakan bila ada:

- versi build, OS host, dan GPU
- langkah reproduksi sekecil mungkin
- dampak yang Anda perkirakan (eskalasi dari guest ke host? DoS? kebocoran data?)
- log atau berkas diagnostik — **tetapi jangan sertakan data pribadi atau isi file pengguna**

Kami akan mengonfirmasi penerimaan dalam 7 hari dan memberi perkiraan jadwal perbaikan.
Koordinasi pengungkapan dilakukan sebelum publikasi.

## Model ancaman

Batas kepercayaan proyek ini:

```
APK tak dipercaya → kernel guest → virtio (fs/snd/input/net) → supervisor host → file pengguna host
```

Area yang paling diperhatikan:

| Area | Risiko |
|---|---|
| **virtio-fs** | path traversal, symlink escape — guest menulis di luar folder bersama |
| **RPC via `hvc3`** | frame rusak, frame raksasa, kebanjiran permintaan |
| **Intent guest → host** | APK memicu `ACTION_VIEW` untuk mengeksekusi sesuatu di host |
| **Batas memori guest** | guest OOM menekan host sampai tidak responsif |
| **Integritas update** | image atau kernel tidak bertanda tangan |

Sesuai desain, setiap permukaan di atas punya tes dan mekanisme kegagalan yang
didefinisikan di [dokumen desain §5](docs/design/2026-12-01-serapis-design.md).

## Di luar cakupan

Hal-hal berikut **bukan** kerentanan dan tidak akan ditangani sebagai laporan keamanan:

- Aplikasi yang menolak berjalan karena Play Integrity atau deteksi root/VM.
  Ini keterbatasan yang sudah didokumentasikan di [README](README.md#batasan-yang-diterima).
- Aplikasi VPN yang tidak berfungsi. User-mode NAT tidak mendukung TUN.
- Aplikasi yang mendeteksi bahwa dirinya berjalan di VM.
- Upaya menembus DRM (Widevine L1 tidak tersedia).
- Serangan yang membutuhkan akses fisik atau hak administrator pada host.

## Prinsip yang kami pegang

1. Guest tidak pernah dipercaya, termasuk sistem Android di dalamnya.
2. File yang dibagikan ke guest dibatasi pada folder yang dipilih pengguna.
3. Image dan kernel diperbarui dengan tanda tangan; update unsigned ditolak.
4. Tidak ada telemetri, sehingga tidak ada data pengguna yang keluar tanpa izin.
