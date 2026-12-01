# 0002 — Lisensi Apache-2.0

- **Tanggal:** 2026-12-01
- **Status:** Diterima

## Konteks

Serapis adalah lapisan kompatibilitas tingkat sistem yang akan:

- menautkan crosvm (BSD-3-Clause) dan gfxstream (Apache-2.0)
- menjalankan kernel Linux (GPL-2.0-only) di dalam VM
- berurusan dengan grafis, GPU, dan codec video — wilayah dengan eksposur paten nyata
- perlu diadopsi oleh distro Linux, vendor perangkat, dan mungkin produk komersial agar
  berguna

Tiga kandidat yang dipertimbangkan: **MIT**, **Apache-2.0**, **GPL-3.0**.

## Keputusan

Proyek dilisensikan di bawah **Apache License 2.0**.

Alasan, berurutan menurut bobot:

1. **Hibah paten eksplisit (§3).** MIT tidak memberikan hibah paten sama sekali. Untuk
   proyek yang menyentuh dekode video, komposisi GPU, dan virtualisasi, celah itu bukan
   teoretis. Apache-2.0 memberi hibah paten dari setiap kontributor, dan mencabutnya bila
   kontributor tersebut menggugat proyek.
2. **Klausa merek dagang (§6).** Sejalan langsung dengan keputusan L4 — proyek tidak
   boleh menyiratkan afiliasi dengan Google. MIT tidak mengatur ini.
3. **Kompatibilitas dependensi.** BSD-3, Apache-2.0, dan MIT semuanya kompatibel satu arah
   ke Apache-2.0. GPL-2.0 pada kernel tetap di sisi VM dan tidak menyentuh kode host,
   karena batas proses dan syscall yang sama yang membuat Android sendiri sah.
4. **Adopsi.** Lapisan kompatibilitas hanya berguna kalau dipakai. GPL-3.0 menghalangi
   distro dan vendor mengintegrasikannya tanpa membuka seluruh produk mereka — persis
   hal yang membuat Wine memilih LGPL, bukan GPL.

## Alternatif yang ditolak

**MIT.** Paling sederhana, tetapi tidak memberi hibah paten dan tidak punya klausa merek
dagang. Kesederhanaannya tidak sebanding dengan risiko yang ditinggalkannya pada proyek
yang memuat codec dan driver grafis.

**GPL-3.0.** Pilihan yang benar bila tujuan utamanya mencegah fork proprietary. Namun
kewajiban copyleft inti proyek ini sudah sebagian terpenuhi lewat kernel GPL-2.0, sementara
GPL-3.0 akan mempersempit adopsi secara signifikan. Proyek tidak memilih lisensi untuk
memaksa, tetapi untuk mempermudah.

## Konsekuensi

- Semua kontribusi masuk di bawah Apache-2.0 (inbound = outbound). Tidak ada CLA; cukup
  DCO sign-off.
- Berkas `NOTICE` wajib ikut serta dalam setiap redistribusi (§4d), dan atribusi pihak
  ketiga dipelihara di `ATTRIBUTION.md`.
- Kewajiban GPL-2.0 atas kernel tetap berdiri sendiri dan dipenuhi lewat publikasi source
  dan skrip build, sesuai dokumen desain §9.3 (L2).
- Lisensi ini dapat ditinjau ulang bila arah proyek berubah — lewat ADR baru, bukan
  suntingan pada ADR ini.
