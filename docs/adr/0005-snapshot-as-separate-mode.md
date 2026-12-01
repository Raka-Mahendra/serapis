# 0005 — Snapshot sebagai mode terpisah, bukan fitur default

- **Tanggal:** 2026-12-01
- **Status:** Diterima
- **Mengubah:** dokumen desain §1, §2 (M1), §3.1, §4, dan R6

## Konteks

Desain awal menjadikan snapshot/restore sebagai mekanisme startup: "Startup =
snapshot/restore", target "resume < 3 detik", dan snapshot diambil otomatis setelah boot
pertama. Snapshot juga disebut sebagai bagian dari alur iterasi developer (ADR-0003).

Tiga sumber membatalkan asumsi bahwa snapshot bisa menjadi jalur default.

1. Dokumentasi Cuttlefish menyatakan snapshot hanya didukung di x86_64, **virtio-fs harus
   dimatikan** saat mengambil snapshot, dan **hanya mode GPU `guest_swiftshader`** yang
   didukung. Mode grafis akselerasi tidak didukung.
2. Dokumentasi crosvm menyebut snapshot "highly experimental", "100% not supported",
   hanya mendukung perangkat yang sangat terbatas, dan formatnya "not stable" — direktori
   berisi berkas CBOR per komponen.
3. crosvm menyatakan restore ke VM yang sedang berjalan "not supported, and may never be";
   pendekatan yang didukung adalah membuat VM baru dari snapshot.

Kombinasi yang sudah dikunci Serapis — gfxstream + virtio-fs + snapshot — belum bisa hidup
di satu konfigurasi yang sama hari ini. Menjanjikannya sebagai startup default berarti
menjanjikan sesuatu yang tidak bisa dikirim.

## Keputusan

Snapshot diperlakukan sebagai **mode kompatibilitas terpisah**, bukan fitur yang selalu aktif.

| Mode | Grafis | virtio-fs | Snapshot | Dipakai untuk |
|---|---|---|---|---|
| **Akselerasi** (default) | gfxstream | ya | tidak | pemakaian normal, performa |
| **Snapshot** (khusus) | `guest_swiftshader` | tidak | ya | tes otomatis, demo, kondisi awal bersih |

Aturan yang mengikat:

1. **Cold boot adalah jalur default.** Tidak ada janji waktu boot dari snapshot.
2. **Snapshot hanya ditawarkan bila mode grafis dan virtio-fs kompatibel**, dan UI
   menyatakan bahwa mengaktifkannya akan mematikan akselerasi grafis serta berbagi berkas.
3. **Snapshot diberi versi oleh Serapis sendiri** (nomor skema + hash image + hash kernel +
   hash konfigurasi). Snapshot dari versi lain ditolak, bukan dicoba.
4. **Tidak ada janji portabilitas** snapshot antar rilis Serapis.
5. **Iterasi developer tidak bergantung pada snapshot.** Jalur cepatnya adalah
   `adb install -r` tanpa reboot guest, bukan restore VM.

## Alternatif yang ditolak

**Tetap menjadikan snapshot jalur default dan mengorbankan gfxstream.** Ini membalik
prioritas proyek: grafis akselerasi adalah alasan produk ini ada, sedangkan waktu boot 3
detik adalah kenyamanan. Menukar yang pertama untuk yang kedua adalah kesalahan urutan.

**Menunda seluruh fitur sampai crosvm mendukungnya.** Snapshot tetap berguna untuk tes
otomatis dan demo, yang justru tidak butuh grafis akselerasi. Menahannya sampai sempurna
berarti kehilangan alat yang sudah bisa dipakai sekarang.

## Konsekuensi

- Target waktu boot berubah dari "resume < 3 detik" menjadi **cold boot < 15 detik sampai
  layar pertama tampil** pada mesin target, diukur di M0 dan dijadikan angka di M1.
- Metrik "RAM idle < 3 GB" tetap, tetapi diukur setelah cold boot, bukan setelah restore.
- Doze (idle 3 menit) tetap ada, tetapi doze bukan snapshot: ia hanya mem-pause vCPU dan
  membekukan tampilan. Ini tidak terhalang batasan di atas.
- Alur tes L4 yang memakai snapshot harus menyatakan mode grafisnya secara eksplisit.
- R6 diubah: dari "snapshot terikat hash image" menjadi "snapshot hanya pada mode
  kompatibel, terikat skema versi dan hash".
- Bila crosvm kelak mendukung snapshot pada rutabaga/gfxstream, keputusan ini ditinjau lewat
  ADR baru — bukan dengan mengubah berkas ini.
