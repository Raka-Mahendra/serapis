# Rencana M4 — Backend container Linux

> **Status: garis besar.** M4 hanya untuk Linux. Ia memperkenalkan backend kedua, sehingga
> angkanya baru bisa diukur setelah M3 selesai.

**Tujuan:** aplikasi yang sama berjalan di Linux dengan overhead CPU lebih rendah, memakai
container bukan VM, **tanpa** menambah kode GPL dari Waydroid.

**Durasi perkiraan:** 4 minggu, part-time.

---

## 1. Syarat masuk

| Syarat | Alasan |
|---|---|
| M3 selesai | antarmuka backend harus sudah terbukti di dua OS |
| `trait Hypervisor`/`trait Backend` stabil | M4 adalah implementasi kedua, bukan desain ulang |
| Uji penerimaan M1 bisa dijalankan otomatis | M4 harus lulus uji yang sama |

## 2. Batas lisensi

Waydroid adalah **GPL-3.0**. Yang boleh diambil hanya **ide dan nama berkas konfigurasi**;
kode tidak boleh disalin, ditautkan, atau diterjemahkan baris per baris. Implementasi di sini
ditulis dari dokumentasi kernel dan container (namespaces, `binderfs`, `ashmem`/`memfd`).

Sebelum tugas 1 dimulai, daftar berkas yang dibaca dari Waydroid dicatat di berkas bukti,
beserta pernyataan bahwa tidak ada kode yang disalin.

## 3. Yang dibangun

| Komponen | Tanggung jawab |
|---|---|
| `serapis-backend-container` | implementasi `trait Backend` di atas namespaces + `binderfs` |
| `ContainerSpec` | padanan `LaunchSpec`: mount, namespace, capability |
| Penemuan modul kernel | periksa `binder_linux`, `ashmem_linux`/`memfd`, `binderfs` |
| Fallback | bila modul tidak ada, laporkan dan tawarkan mode VM, jangan gagal diam-diam |

## 4. Daftar tugas

| # | Tugas | Perkiraan | Bukti selesai |
|---|---|---|---|
| 1 | Deteksi prasyarat kernel | 3 hari | laporan JSON yang menyebut modul mana yang hilang |
| 2 | `ContainerSpec` + `argv` yang setara `LaunchSpec` | 4 hari | tes: invarian yang sama dengan VM |
| 3 | Mount image AOSP ke rootfs container | 1 mgg | shell di container menyala |
| 4 | `binderfs` + `memfd` untuk ashmem | 1 mgg | satu app berjalan |
| 5 | Jembatani `hvc` → soket Unix di host | 4 hari | codec yang sama dipakai tanpa perubahan |
| 6 | Grafik: jalur yang sama dengan M1 atau software | 4 hari | jendela berisi |
| 7 | Uji penerimaan M1 di backend container | 2 hari | tabel penerimaan terisi |
| 8 | Ukur overhead CPU terhadap VM | 2 hari | angka p50/p95 untuk keduanya |

## 5. Syarat keluar

| Gate | Syarat |
|---|---|
| Fungsional | uji penerimaan M1 lulus di backend container |
| Lisensi | tidak ada kode GPL yang disalin; daftar berkas yang dibaca ada di bukti |
| Overhead | CPU idle lebih rendah daripada VM pada mesin yang sama, diukur tiga kali |
| Kegagalan jelas | mesin tanpa modul kernel mendapat pesan yang menyebut modulnya, bukan panic |

## 6. Risiko

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Modul `binder` tidak tersedia di distro umum | M4 hanya jalan di sebagian mesin | deteksi dini + fallback VM |
| Polusi lisensi GPL | proyek harus ganti lisensi | catat sumber bacaan; tinjau diff sebelum merge |
| Dua backend menyimpang | bug hanya muncul di satu | uji penerimaan yang sama untuk keduanya |

## 7. Riwayat revisi

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Garis besar awal | menetapkan batas lisensi sebelum eksplorasi |
