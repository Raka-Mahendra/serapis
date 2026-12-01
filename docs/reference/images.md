# Image dan kanal distribusi

Berkas ini menetapkan bagaimana image guest diperoleh, diverifikasi, dan diperbarui.
Ia juga menetapkan bagaimana pengguna bisa membawa image sendiri — jalur yang sama yang
dibutuhkan untuk varian BYO-Play tanpa proyek mendistribusikan apa pun milik Google.

## 1. Tiga sumber image

| Sumber | Kapan dipakai | Siapa yang bertanggung jawab atas isinya |
|---|---|---|
| **Kanal resmi** | default, pengguna biasa | proyek; hanya image hasil build AOSP sendiri |
| **Folder pra-instal** | pengguna membawa image sendiri, offline, atau varian komunitas | pengguna |
| **Build lokal** | kontributor, audit lisensi, BYO-Play | pengguna |

Urutan pencarian saat `serapis init`:

```
1. --image <path>            → pakai, verifikasi hash
2. folder pra-instal          → pakai, verifikasi hash bila manifest tersedia
3. kanal resmi                → unduh bila tidak ada, verifikasi hash
4. gagal                      → kode keluar 3, dengan pesan yang menyebut ketiga opsi
```

Folder pra-instal diperiksa pada lokasi berikut, berurutan. Pola ini diambil dari Waydroid
(`preinstalled_images_paths`), yang memungkinkan paket distro atau pengguna menyediakan image
tanpa server distribusi.

| OS | Lokasi |
|---|---|
| Linux | `$XDG_DATA_HOME/serapis/extra/images`, `/usr/share/serapis/extra/images` |
| Windows | `%LOCALAPPDATA%\Serapis\extra\images`, `%PROGRAMDATA%\Serapis\extra\images` |

Bila image ditemukan di folder pra-instal, unduhan dilewati dan kanal disetel `null`.
Proyek tidak pernah menyentuh isi image yang dibawa pengguna.

## 2. Format kanal

Dua kanal terpisah, seperti Waydroid memisahkan sistem dan vendor. Pemisahan ini penting
karena image sistem (Android) dan vendor (driver, HAL) punya siklus rilis berbeda.

```json
{
  "response": [
    {
      "datetime": 1790000000,
      "id": "9f2c...e41",
      "url": "https://example.invalid/serapis/system/2026-12-01/system.zip",
      "size": 1288490188
    }
  ]
}
```

| Kunci | Aturan |
|---|---|
| `response` | larik; entri dengan `datetime` terbesar adalah kandidat |
| `datetime` | detik epoch; **bukan** tanggal yang bisa dibaca manusia |
| `id` | SHA-256 dari berkas `url`; wajib, bukan opsional |
| `url` | HTTPS saja |
| `size` | byte; dipakai untuk menolak unduhan terpotong sebelum hashing |

Aturan pemilihan: unduh entri dengan `datetime` **lebih baru** dari yang tersimpan. Jika
`datetime` sama, tidak ada unduhan. Ini mencegah unduhan berulang pada setiap `init`.

## 3. Verifikasi

| Tahap | Pemeriksaan | Kegagalan |
|---|---|---|
| sebelum unduh | skema JSON valid, `url` HTTPS | tolak kanal, pakai image lokal |
| setelah unduh | ukuran = `size` | hapus berkas, ulangi sekali |
| setelah unduh | SHA-256 = `id` | **hapus berkas, jangan pernah ekstrak** |
| setelah ekstrak | struktur direktori sesuai manifest | hapus, laporkan |
| saat boot | hash image + kernel + konfigurasi cocok dengan manifest | tolak boot, minta `init` |

Berkas yang gagal verifikasi dihapus, bukan disimpan dengan nama `.bad`. Menyimpan berkas
gagal berarti cepat atau lambat ada yang memakainya.

## 4. Kompatibilitas

Image membawa manifest yang menyatakan:

```json
{
  "schema": 1,
  "android": "15",
  "abi": "x86_64",
  "kernel": "6.1-gki",
  "supervisor_min": "0.2.0",
  "built_from": "aosp-tag android-15.0.0_r1"
}
```

Supervisor menolak image bila `schema` lebih besar dari yang dikenalnya, atau bila
`supervisor_min` lebih tinggi dari versinya sendiri. Penolakan terjadi **sebelum** VM
dijalankan, dengan pesan yang menyebut kedua versi.

## 5. Lisensi image

- Image di kanal resmi hanya boleh berasal dari build AOSP sendiri, dengan kewajiban lisensi
  komponen (termasuk GPL-2.0 kernel) dipenuhi lewat publikasi sumber dan skrip build.
- Artefak CI AOSP pihak ketiga **tidak** dipakai untuk distribusi. Status redistribusinya
  belum dinyatakan secara eksplisit; sampai itu jelas, ia hanya boleh dipakai untuk
  pengembangan lokal.
- Image yang ditandatangani Google (varian `google_apis`, `google_apis_playstore`) tidak
  pernah masuk kanal resmi.
- GApps tidak pernah didistribusikan dalam bentuk apa pun, termasuk sebagai "contoh".

## 6. Sumber

- Waydroid, `tools/helpers/images.py` dan `tools/config/__init__.py` — skema `response`,
  verifikasi `id` sebagai SHA-256, dua kanal, `preinstalled_images_paths` —
  <https://github.com/waydroid/waydroid/blob/main/tools/helpers/images.py>
- AOSP, lisensi dan header —
  <https://source.android.com/docs/setup/about/licenses>
