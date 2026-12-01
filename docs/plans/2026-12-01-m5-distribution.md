# Rencana M5 — Distribusi

> **Status: garis besar.** Isi M5 bergantung pada backend yang lulus M1 dan pada keputusan
> lisensi yang belum diambil (r8brain, build image sendiri).

**Tujuan:** pengguna memasang Serapis di mesin bersih tanpa Android SDK, tanpa compiler, dan
tanpa langkah manual yang tidak tertulis — di Windows 11 x64 dan Linux x64.

**Durasi perkiraan:** 3–4 minggu, part-time.

---

## 1. Syarat masuk

| Syarat | Alasan |
|---|---|
| M1 lulus di OS target | tidak mendistribusikan yang belum terbukti |
| Build image sendiri tersedia | artefak CI AOSP tidak boleh didistribusikan (GPL-2.0 kernel) |
| Audit lisensi r8brain selesai | DLL ikut paket rilis |
| Berkas `NOTICE` dan `ATTRIBUTION` lengkap | kewajiban Apache-2.0 dan CC BY 3.0 |

## 2. Yang dibangun

| Komponen | Tanggung jawab |
|---|---|
| Image builder | membangun image dari source, menandatangani, menerbitkan manifest SHA-256 |
| Kanal rilis | `stable` dan `beta`, manifest JSON yang bisa diverifikasi |
| Installer Windows | MSI atau `winget`, tanpa WebView2 (ADR-0006) |
| Paket Linux | `.deb`, `.rpm`, Flatpak; dependensi runtime dicatat |
| Pembaruan | cek manifest, unduh delta bila ada, verifikasi tanda tangan |
| Diagnostik | `serapis log --bundle` yang mengumpulkan tanpa data pribadi |

## 3. Daftar tugas

| # | Tugas | Perkiraan | Bukti selesai |
|---|---|---|---|
| 1 | Reproducible image build | 1 mgg | dua build menghasilkan SHA-256 yang sama |
| 2 | Manifest rilis + tanda tangan | 4 hari | manifest palsu ditolak klien |
| 3 | Installer Windows | 4 hari | terpasang di VM Windows bersih |
| 4 | Paket Linux (.deb/.rpm/Flatpak) | 1 mgg | terpasang di container distro bersih |
| 5 | `serapis update check` + verifikasi | 4 hari | versi lama menolak manifest yang tidak ditandatangani |
| 6 | `serapis log --bundle` | 3 hari | bundel tidak memuat path pengguna |
| 7 | Uji pemasangan di 4 mesin bersih (2 OS × 2 distro/edisi) | 1 mgg | tabel bukti |
| 8 | Penerimaan M5 dan rilis v1.0.0 | 3 hari | tag + catatan rilis |

## 4. Syarat keluar

| Gate | Syarat |
|---|---|
| Mesin bersih | pemasangan berhasil tanpa compiler, SDK, atau WebView tambahan |
| Verifikasi | image dan manifest diverifikasi dengan SHA-256 sebelum dijalankan |
| Lisensi | `NOTICE` menyebut crosvm, gfxstream, r8brain, dan Bugdroid (CC BY 3.0) |
| Pembaruan | manifest tanpa tanda tangan sah ditolak, dengan pesan yang jelas |
| Diagnostik | bundel log bisa dibuka di mesin lain tanpa data pribadi |

## 5. Risiko

| Risiko | Dampak | Mitigasi |
|---|---|---|
| r8brain tidak boleh didistribusikan | audio Windows harus dibangun ulang | audit sebelum tugas 1; bila perlu, resampler alternatif |
| Build image sendiri belum reproducible | manifest tidak bermakna | dibuktikan di tugas 1, bukan diasumsikan |
| Flatpak sandbox memblokir `/dev/kvm` | paket Flatpak tidak berfungsi | uji di tugas 4; bila gagal, Flatpak tidak dirilis dan itu ditulis |
| Ukuran unduhan besar | pengguna tidak mau memasang | delta update di tugas 5 |

## 6. Riwayat revisi

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Garis besar awal | menetapkan gate distribusi sebelum build pertama |
