# Rencana eksekusi

Satu berkas per milestone. Rencana di sini bukan ringkasan desain — desain menjawab
"apa dan mengapa", rencana menjawab "langkah apa, di berkas mana, diuji bagaimana".

## Aturan

1. **Rencana harus bisa dijalankan tanpa bertanya.** Perintah persis, jalur persis,
   keluaran yang diharapkan. Kalau sebuah langkah tidak bisa ditulis sejelas itu, ia
   belum siap dikerjakan.
2. **Milestone ditutup oleh bukti, bukan oleh opini.** Setiap gate punya angka atau
   berkas hasil. Hasilnya masuk `docs/evidence/`, bukan ke kepala pelaksana.
3. **Rencana boleh direvisi, tapi tidak boleh diabaikan diam-diam.** Revisi dicatat di
   tabel riwayat berkas rencana, dengan alasan.
4. **Rencana yang bergantung pada hasil milestone sebelumnya berstatus garis besar.**
   Menulis 200 langkah untuk M4 sebelum M0 selesai adalah fiksi, bukan persiapan.
5. **Setiap tugas berakhir dengan commit.** Satu tugas = satu perubahan yang bisa
   ditinjau.

## Urutan dan status

| Milestone | Berkas | Status | Boleh dimulai |
|---|---|---|---|
| M0 | [2026-12-01-m0-feasibility.md](2026-12-01-m0-feasibility.md) | **Sedang berjalan (Linux VM aktif; Windows menunggu WHPX)** | host Linux (`serapis-m0-linux`) lulus prasyarat bersyarat; Tugas 1 selesai (lihat [bukti prasyarat](../evidence/2026-12-01-m0-prerequisites.md) dan [bukti Linux](../evidence/2026-12-01-m0-linux.md)) |
| M1 | [2026-12-01-m1-single-window.md](2026-12-01-m1-single-window.md) | **Rinci** | setelah gate M0 |
| M2 | [2026-12-01-m2-google-layer.md](2026-12-01-m2-google-layer.md) | Garis besar | setelah M5 atau permintaan nyata |
| M3 | [2026-12-01-m3-per-app-windows.md](2026-12-01-m3-per-app-windows.md) | Garis besar + prototipe | setelah M1 stabil |
| M4 | [2026-12-01-m4-container-backend.md](2026-12-01-m4-container-backend.md) | Garis besar | setelah M3 |
| M5 | [2026-12-01-m5-distribution.md](2026-12-01-m5-distribution.md) | Garis besar | setelah M4 |

Keenam berkas sudah ada. M0 dan M1 ditulis sampai tingkat perintah karena keduanya dikerjakan
tanpa informasi baru dari milestone sebelumnya. M2–M5 sengaja berhenti di garis besar: isinya
bergantung pada hasil M0 (backend Windows) dan M1 (kepemilikan jendela), dan menulis langkah
rinci sebelum itu adalah fiksi.

Urutan eksekusi: **M0 → M1 → M3 → M4 → M5**. M2 tidak di jalur kritis (ADR-0003).

## Gerbang keputusan M0

M0 bukan demonstrasi, ia pemutus. Tiga keputusan diambil di akhirnya:

| Keputusan | Syarat lulus | Bila gagal |
|---|---|---|
| Windows tetap target v1 | Boot headless + gfxstream ke jendela berjalan di WHPX dalam 5 hari kerja per item | Backend Windows pindah ke QEMU, atau v1 Linux-only dan Windows jadi v1.5 |
| gfxstream dipakai di jalur utama | fps app GLES ≥ 15 dan latensi p95 ≤ 100 ms di KVM | Rantai fallback virgl → perangkat lunak; catat sebagai keterbatasan |
| Kanal `hvc` berjumlah lima | Guest melihat `/dev/hvc0`–`/dev/hvc4` | Satu port dengan id aliran 1 byte; ADR-0004 direvisi |

Gerbang ini sengaja ditulis sebelum pengukuran, supaya angkanya tidak bisa disesuaikan
setelah terlihat.

## Mulai di sini

Pemeriksaan §0 untuk Linux sudah lulus bersyarat melalui VM VirtualBox lokal `serapis-m0-linux`
(`/dev/kvm` aktif, `preflight-linux.sh` dan `cargo xtask ci` keluar `0`, keterbatasan `--mem 2048`
dan tanpa passthrough Vulkan untuk Tugas 8). Tugas 1 (build crosvm Linux + verifikasi CLI) sudah
selesai ([bukti Linux](../evidence/2026-12-01-m0-linux.md)).

Untuk sisi Windows, WHPX masih belum aktif dan menunggu elevasi Administrator
([bukti prasyarat](../evidence/2026-12-01-m0-prerequisites.md) dan
[bukti Windows](../evidence/2026-12-01-m0-windows.md)), sehingga Tugas 10–11 belum dimulai.

Untuk host Linux, [panduan host M0](2026-12-01-m0-linux-host.md) menyebut kriteria mesin,
pilihan host, dan cara bootstrap; `tools/m0/preflight-linux.sh` memeriksa semua syaratnya
tanpa mengubah sistem.

Setelah itu, urutan pertama:

1. Periksa ulang tabel prasyarat §0 rencana M0 di mesin Linux dan Windows. Jangan lanjut bila
   `/dev/kvm` atau Windows Hypervisor Platform belum aktif.
2. Unduh `cvd-host_package.tar.gz` dan image `aosp_cf_x86_64_phone-userdebug` dari
   <https://ci.android.com>, lalu catat build ID-nya. Image ini hanya untuk pengembangan
   lokal.
3. Jalankan `cargo xtask ci` di repositori. Semua hijau berarti scaffold siap dan kegagalan
   berikutnya berasal dari M0, bukan dari perkakas.

Rencana M0 dimulai dengan membekukan crosvm dan merekam flag-nya, bukan dengan menjalankan
VM. Itu disengaja: setiap argumen di kode adalah hipotesis sampai `crosvm run --help`
membenarkannya.

## Cara menutup milestone

1. Jalankan gate di berkas rencana milestone.
2. Tulis `docs/evidence/YYYY-MM-DD-mN-<topik>.md` dengan angka mentah dan perintah yang
   menghasilkannya.
3. Perbarui status di `docs/design/` bila ada keputusan yang berubah.
4. Bila keputusan berubah, tulis ADR — bukan suntingan diam-diam.
5. Commit rencana yang direvisi bersama buktinya.
