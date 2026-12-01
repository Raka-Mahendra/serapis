# 0006 — Shell memakai egui, bukan Tauri

- **Tanggal:** 2026-12-01
- **Status:** Diterima
- **Memutuskan:** pilihan toolkit untuk komponen 1 (Shell) pada dokumen desain §1

## Konteks

Dokumen desain menyebut "Rust + egui/Tauri" tanpa memilih. Pilihan itu tidak bisa ditunda
sampai M1 karena menentukan bagaimana jendela host dibuat, bagaimana surface gfxstream
ditempel, dan dependensi apa yang harus dibawa installer di dua OS.

Kebutuhan Shell sebenarnya sempit:

| Kebutuhan | Sifat |
|---|---|
| Satu jendela besar berisi surface guest (M1) | blit tekstur + input |
| Daftar aplikasi, pengaturan, layar gagal | UI biasa |
| Per-app window (M3) | banyak jendela, satu per task |
| Tanpa server lokal, tanpa port | batasan keamanan §5 |
| Satu binary, dua OS | distribusi M5 |

## Keputusan

Shell memakai **egui lewat `eframe`**.

## Alasan

1. **Surface guest bukan halaman web.** Jalur frame berakhir di shared memory gfxstream.
   Shell harus bisa melakukan salah satu dari dua hal: menempelkan jendela anak milik crosvm
   ke dalam bingkainya, atau menerima tekstur dari shared memory. `eframe` bisa melakukan
   keduanya karena ia memegang handle jendela asli; Tauri harus melewati WebView, yang berarti
   satu salinan dan satu konteks GPU tambahan di jalur terpanas. Mana yang dipakai diputuskan
   di M1 ([ADR-0007](0007-window-ownership.md)).
2. **Tidak ada runtime tambahan di OS pengguna.** Tauri membutuhkan WebView2 di Windows dan
   `webkit2gtk` di Linux. Keduanya menambah permukaan pembaruan keamanan yang tidak dimiliki
   proyek ini, dan `webkit2gtk` menambah beban paket di distro.
3. **Banyak jendela native itu mudah di `eframe`.** M3 membutuhkan satu jendela host per
   task Android; membuat jendela tambahan dengan viewport sendiri adalah API yang sudah ada.
4. **Tidak ada lapisan JS.** Seluruh kode yang berjalan di host berbahasa Rust, sehingga
   `unsafe` tetap terkonsentrasi di crate FFI dan tidak ada batas IPC baru yang perlu diuji.

## Alternatif yang ditolak

**Tauri.** Ditolak karena dua alasan di atas, bukan karena kualitasnya: untuk aplikasi yang
isinya formulir dan teks, WebView adalah pilihan yang baik. Serapis memblit frame 60 kali
per detik; itu kasus yang salah untuk WebView.

**Slint.** Layak secara teknis, tetapi menambah bahasa deklaratif dan toolchain build sendiri
untuk UI yang jumlah layarnya kurang dari sepuluh. Biaya belajarnya tidak dibayar kembali.

**Win32/Cocoa langsung.** Dua implementasi, dua bug set, tanpa keuntungan yang sebanding.

## Konsekuensi

- `eframe` menjadi dependensi crate `serapis-shell`; ia tidak masuk `serapis-supervisor` atau
  `serapis-hypervisor`, supaya supervisor tetap bisa diuji headless di CI.
- Kepemilikan jendela guest (anak jendela vs tekstur) belum diputuskan di sini; ia diukur dan
  diputuskan lewat [ADR-0007](0007-window-ownership.md) pada awal M1. ADR ini hanya
  memutuskan toolkit, bukan cara surface ditempel.
- Tema dan tata letak ditulis manual; tidak ada stylesheet, tidak ada font web. Ini
  konsekuensi yang diterima, bukan yang tersembunyi.
- Aksesibilitas mengikuti apa yang disediakan `accesskit` di dalam `eframe`. Bila di M3
  ditemukan celah yang menghalangi penggunaan keyboard penuh, itu dicatat sebagai
  keterbatasan — bukan diselesaikan dengan mengganti toolkit di tengah jalan.
- Distribusi M5 tidak perlu menyertakan WebView2 atau `webkit2gtk`.
