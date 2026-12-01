# 0003 — Pengguna pertama: developer

- **Tanggal:** 2026-12-01
- **Status:** Diterima

## Konteks

Lapisan kompatibilitas bisa diarahkan ke dua audiens yang berbeda kebutuhan:

**Pengguna biasa** membutuhkan aplikasi populer berjalan. Itu berarti Play Services, akun
Google, notifikasi push, dan aplikasi komersial — yang membawa serta risiko hukum
redistribusi, perang Play Integrity, dan permukaan dukungan yang sangat luas.

**Developer** membutuhkan APK-nya sendiri berjalan untuk diuji. Itu berarti `adb`,
`logcat`, iterasi cepat, dan kontrol atas guest — tanpa perlu Play Store sama sekali.

Keduanya menuntut prioritas berbeda, dan mengerjakan keduanya sekaligus tidak mungkin.

## Keputusan

**Developer adalah pengguna pertama. Pengguna biasa menyusul setelah v1 stabil.**

Konsekuensi urutan eksekusi: M0 → M1 → M3 → M4 → M5. **M2 (Google layer) keluar dari jalur
kritis** dan dikerjakan hanya bila ada permintaan nyata, atau setelah M5.

## Alasan

1. **Risiko terbesar hilang dari jalur kritis.** Play Integrity tidak bisa dilewati, GApps
   tidak bisa didistribusikan. Selama targetnya developer, dua masalah yang tidak punya
   solusi teknis itu tidak perlu diselesaikan untuk merilis sesuatu yang berguna.
2. **Developer memaafkan kekurangan yang tidak dimaafkan pengguna biasa.** Jendela tunggal,
   audio yang belum sempurna, atau tidak ada Play Store dapat diterima oleh orang yang
   sedang menguji APK-nya. Pengguna biasa akan menghapus aplikasi.
3. **Umpan balik lebih tajam.** Developer melaporkan "gfxstream gagal di resize 4K" atau
   "vsock mati setelah suspend" — laporan yang bisa langsung ditindaklanjuti. Pengguna
   biasa melaporkan "WhatsApp tidak bisa dibuka".
4. **Distribusi lebih mudah.** Developer mengunduh dari GitHub. Pengguna biasa menuntut
   installer, tanda tangan kode, dan dukungan.

## Konsekuensi

**Yang ditambahkan ke M1:**

- `adb connect` ke guest lewat loopback, bukan jaringan
- streaming `logcat` ke terminal host
- reinstall APK cepat tanpa reboot guest
- satu perintah CLI: install + launch + screenshot

> **Revisi 2026-12-01.** Dua butir asli di atas tidak lagi berlaku setelah riset prior
> art. Transport `adb` bukan vsock melainkan loopback di dalam NAT slirp, karena kanal
> kontrol pindah ke virtio-console ([ADR-0004](0004-hvc-control-channel.md)). Butir
> "snapshot/restore sebagai bagian dari alur iterasi" dicabut: snapshot hanya sah pada
> mode grafis perangkat lunak dan tanpa virtio-fs, sedangkan M1 memakai keduanya
> ([ADR-0005](0005-snapshot-as-separate-mode.md)). Iterasi cepat dicapai dengan
> `adb install -r`, bukan restore VM.

**Yang berubah:**

- Pesan error harus setara developer: log lengkap, `trace_id`, bundle diagnostik — bukan
  kalimat yang disederhanakan untuk konsumen.
- Dokumentasi wajib memuat alur "menguji APK Anda di Serapis", bukan hanya "cara install".
- M2 diturunkan prioritasnya, dan bila dikerjakan nanti, bentuknya mengikuti keputusan
  BYO-Play di dokumen desain §9.10.

**Yang tidak berubah:**

- Arsitektur. Developer dan pengguna biasa memakai lapisan integrasi yang sama; hanya
  prioritas fiturnya berbeda.
- Batasan. Aplikasi banking tetap tidak akan jalan, untuk siapa pun.
