# Bukti

Satu berkas per milestone atau per keputusan. Berkas di sini memuat **angka mentah** dan
perintah yang menghasilkannya — bukan ringkasan yang menyenangkan.

## Aturan

1. **Setiap angka disertai perintah.** “fps 42” bukan bukti; “42 fps dari
   `dumpsys SurfaceFlinger --latency`, perintah di blok berikutnya” adalah bukti.
2. **Tiga kali pengukuran.** Laporkan p50, p95, dan max. Satu angka adalah anekdot.
3. **Catat mesinnya.** CPU, RAM, GPU, versi driver, dan versi OS. Angka dari mesin lain tidak
   boleh ditulis sebagai angka proyek.
4. **Tulis hasil yang gagal.** Berkas bukti yang hanya memuat keberhasilan bukan bukti, ia
   brosur.
5. **Berkas besar tidak masuk git.** Artefak mentah (log, PNG, rekaman) masuk `run/`, yang
   di-ignore. Yang di-commit hanya berkas markdown dan skrip pengolah.
6. **Tidak ada angka yang diubah setelah gate diputuskan.** Revisi ditandai di tabel riwayat
   berkas bukti, dengan tanggal dan alasan.

## Tabel berkas

| Berkas | Milestone | Isi |
|---|---|---|
| `2026-12-01-m0-linux.md` | M0 | baseline Cuttlefish, replay argv, `adb`/slirp, `hvc`, gfxstream, latensi |
| `2026-12-01-m0-windows.md` | M0 | build crosvm, boot WHPX, klasifikasi gfxstream A/B/C/D |
| `2026-12-01-m0-decision.md` | M0 | putusan gate dan konsekuensinya |
| `2026-12-01-m1-window-spike.md` | M1 | prototipe kepemilikan jendela (ADR-0007) |
| `2026-12-01-m1-ci.md` | M1 | bukti PR merah saat kontrak berubah |
| `2026-12-01-m1-acceptance.md` | M1 | tabel penerimaan dua OS |

Berkas dibuat saat milestone yang bersangkutan dimulai, bukan sebelum. Berkas kosong yang
menunggu diisi lebih buruk daripada tidak ada berkas: ia terlihat seperti kemajuan.

## Format minimum

Berkas bukti dibuka dengan tabel identitas, lalu satu bagian per pengukuran:

    # <milestone> — <topik>

    | Butir | Nilai |
    |---|---|
    | tanggal | |
    | OS / versi | |
    | CPU / RAM / GPU | |
    | versi driver | |
    | commit crosvm | |
    | build ID image | |

    ## <pengukuran>

    Perintah: <perintah persis dalam blok kode>

    Keluaran: <keluaran persis, dipotong hanya pada bagian yang tidak relevan>

    | Metrik | p50 | p95 | max |
    |---|---|---|---|
    | | | | |

Blok di atas ditulis dengan indentasi empat spasi, bukan pagar kode, supaya berkas ini tidak
memuat pagar bersarang yang membingungkan parser markdown.
