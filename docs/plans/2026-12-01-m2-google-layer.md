# Rencana M2 — Google layer (opsional)

> **Status: garis besar.** M2 tidak berada di jalur kritis (ADR-0003, D9). Rencana ini
> ditulis supaya batas legal dan teknisnya tidak ditemukan ulang saat ada permintaan nyata.
> Angka dan perintah di sini **belum diverifikasi** dan harus diperiksa saat M2 dimulai.

**Tujuan:** pengguna yang membutuhkan Play Store bisa memasangnya sendiri, tanpa Serapis
mendistribusikan satu byte pun milik Google.

**Durasi perkiraan:** 2–3 minggu, part-time.

---

## 1. Syarat masuk

| Syarat | Alasan |
|---|---|
| M5 selesai **atau** ada permintaan pengguna yang tercatat di issue | M2 bukan jalur kritis |
| Auditor hukum sudah membaca §9.10 dokumen desain | risiko utama M2 legal, bukan teknis |
| Image AOSP bisa di-boot dari build sendiri | tanpa itu, M2 menumpang artefak yang tidak boleh didistribusikan |

## 2. Batas yang tidak boleh dilanggar

| Batas | Konsekuensi bila dilanggar |
|---|---|
| Tidak ada GApps, Play Services, atau Play Store di artefak rilis Serapis | proyek menjadi distributor materi berhak cipta |
| Tidak ada tautan ke APK proprietary di repo, dokumentasi, atau installer | proyek ikut mendistribusikan |
| Tidak ada `ro.build.fingerprint` palsu untuk lolos Play Integrity | klaim keamanan palsu; bukan fitur, melainkan penyamaran |
| Dukungan berbentuk **panduan BYO** (bawa sendiri), bukan unduhan | menjaga jarak legal tetap jelas |

## 3. Daftar tugas

| # | Tugas | Perkiraan | Bukti selesai |
|---|---|---|---|
| 1 | Jalur build image sendiri (AOSP 15, target `serapis_x86_64`) | 1 mgg | image buatan sendiri boot di M1 |
| 2 | `serapis image import <zip>` dengan verifikasi tanda tangan | 3 hari | zip yang tidak ditandatangani ditolak |
| 3 | Profil `google` yang mengaktifkan satu partisi tambahan | 3 hari | profil lain tidak terpengaruh |
| 4 | Panduan BYO: dokumen yang menjelaskan cara pengguna membuat/menyediakan sendiri | 3 hari | panduan diuji oleh satu orang di luar proyek |
| 5 | Pemeriksaan `ro.build.fingerprint` tidak dipalsukan | 1 hari | tes membaca properti guest dan menolak nilai yang diubah |
| 6 | Uji satu app yang butuh Play Services | 2 hari | hasil dicatat, termasuk bila gagal |

## 4. Syarat keluar

| Gate | Syarat |
|---|---|
| Legal | tidak ada berkas Google di artefak rilis; diperiksa dengan daftar isi arsip |
| Teknis | Play Store bisa memasang satu aplikasi di profil `google` |
| Isolasi | profil `phone` dan `tablet` tidak berubah perilakunya |
| Dokumentasi | panduan BYO ada dan tidak menautkan unduhan pihak ketiga |

## 5. Risiko

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Audit hukum menyimpulkan BYO tetap berisiko | M2 dibatalkan | keputusan diambil sebelum tugas 1, bukan sesudah |
| Play Integrity menolak semua perangkat non-bersertifikat | app banking tetap tidak jalan | sudah diterima di dokumen desain §2; tidak ada mitigasi |
| Image build sendiri belum stabil | M2 tertunda | M2 menunggu sampai build sendiri layak |

## 6. Riwayat revisi

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Garis besar awal | mencatat batas legal sebelum ada permintaan |
