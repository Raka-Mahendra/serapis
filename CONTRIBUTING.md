# Berkontribusi di Serapis

Terima kasih sudah tertarik. Proyek ini masih di **tahap desain** — belum ada kode yang
bisa dijalankan. Itu mengubah bentuk kontribusi yang berguna, jadi baca dulu bagian
[Di mana kontribusi paling berguna](#di-mana-kontribusi-paling-berguna).

## Kode Etik

Semua partisipasi — issue, diskusi, pull request, review — tunduk pada
[Code of Conduct](CODE_OF_CONDUCT.md). Pelanggaran dilaporkan sesuai prosedur di sana.

## Di mana kontribusi paling berguna

| Prioritas | Bentuk | Contoh |
|---|---|---|
| **Tinggi** | Kritik teknis atas spesifikasi | "gfxstream tidak mendukung X di Windows, rencana ini akan gagal di sini" |
| **Tinggi** | Koreksi legal | "asumsi lisensi di §9.1 salah untuk komponen Y" |
| **Sedang** | Pengalaman lapangan | laporan dari orang yang pernah menjalankan crosvm/Waydroid |
| **Sedang** | Perbaikan dokumentasi | tautan mati, salah ketik, kalimat ambigu |
| **Rendah** | Fitur baru | tunggu sampai M1 punya batas yang jelas |

Kritik yang membatalkan rencana **lebih berharga** daripada pujian. Kalau Anda bisa
menunjukkan bahwa M0 akan gagal, itu kontribusi terbaik yang bisa diberikan sekarang.

## Sebelum membuka pull request

1. **Buka issue lebih dulu** untuk perubahan yang menyentuh keputusan arsitektur atau
   legal. Jangan menulis kode untuk perubahan besar yang belum disepakati.
2. Untuk perbaikan kecil (tautan, salah ketik), pull request langsung boleh.
3. Satu pull request = satu perubahan logis. Jangan gabungkan perbaikan dokumen dengan
   perubahan keputusan.

## Alur pull request

1. Fork, buat branch dari `main` dengan nama deskriptif (`fix/license-matrix`,
   `docs/adr-0003`).
2. Buat perubahan. Untuk dokumentasi, jalankan pemeriksa:

   ```bash
   python -m tools.check_docs
   ```

   Perintah ini memeriksa tautan relatif, keberadaan aset, dan validitas SVG.
   CI menjalankan perintah yang sama, jadi kegagalan lokal = kegagalan CI.

3. Tulis pesan commit mengikuti [Conventional Commits](https://www.conventionalcommits.org/):
   `docs:`, `feat:`, `fix:`, `chore:`, `refactor:`.
4. Tandatangani commit (DCO, lihat bawah).
5. Buka pull request dan isi templatnya.

## Developer Certificate of Origin

Proyek ini memakai **DCO**, bukan CLA. Dengan menandatangani commit, Anda menyatakan
berhak mengirimkan kontribusi tersebut dan menyetujuinya dirilis di bawah lisensi
proyek.

```bash
git commit -s -m "docs: perbaiki matriks lisensi"
```

Baris `Signed-off-by:` akan ditambahkan otomatis. Pull request tanpa sign-off tidak
digabung.

## Konvensi dokumentasi

Repositori ini masih didominasi dokumen, jadi konvensinya ketat:

- **Markdown**, satu kalimat per baris logis — jangan memotong kalimat di tengah untuk
  memenuhi lebar kolom.
- **Akhir baris LF**, tanpa tab. Diatur oleh `.gitattributes` dan `.editorconfig`.
- **Klaim teknis butuh sumber.** Untuk format berkas atau perilaku API, sertakan tautan
  dokumentasi resmi. Tanpa itu, tulis sebagai asumsi eksplisit.
- **Keputusan baru butuh ADR** di [`docs/adr/`](docs/adr/), bukan suntingan diam-diam pada
  dokumen desain. Formatnya ada di [ADR-0001](docs/adr/0001-record-architecture-decisions.md).
- **Kontrak di [`docs/reference/`](docs/reference/) dan profil di [`profiles/`](profiles/)
  adalah antarmuka publik.** Mengubahnya butuh ADR, karena perubahan di sana memaksa
  perubahan di host dan guest sekaligus.
- **Tabel lebih baik daripada paragraf** untuk perbandingan, angka, dan kriteria.

## Yang tidak akan diterima

| Ditolak | Sebab |
|---|---|
| Distribusi ulang GApps, Play Store, atau image Google | pelanggaran hak cipta — lihat dokumen desain §9.1 |
| Menyertakan blob proprietary (libhoudini, Widevine) | lisensi tidak mengizinkan |
| Tautan ke APK bajakan atau situs mirror ilegal | risiko hukum bagi proyek |
| Permintaan melewati Play Integrity / anti-cheat | itu memang di luar cakupan, bukan bug |
| Telemetri atau analytics SDK | bertentangan dengan prinsip 5 |

## Menjalankan pemeriksaan secara lokal

Prasyarat: Python 3.12 atau lebih baru. Tidak ada dependensi eksternal.

```bash
python -m tools.check_docs
```

## Pertanyaan

Buka [Discussion](https://github.com/Raka-Mahendra/Serapis/discussions) untuk pertanyaan
terbuka, atau issue untuk hal yang bisa ditindaklanjuti.
