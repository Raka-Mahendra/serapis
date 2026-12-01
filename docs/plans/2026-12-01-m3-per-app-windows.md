# Rencana M3 — Per-app windows

> **Status: garis besar + satu prototipe wajib.** Isi teknis M3 bergantung pada hasil M1 —
> khususnya keputusan ADR-0007 (kepemilikan jendela). Angka di sini belum diverifikasi.

**Tujuan:** tiga aplikasi berjalan sebagai tiga jendela native yang bisa di-snap, di-minimize,
dan ditutup secara terpisah — bukan satu jendela berisi seluruh Android.

**Durasi perkiraan:** 6–8 minggu, part-time, setelah M1 stabil.

---

## 1. Syarat masuk

| Syarat | Alasan |
|---|---|
| M1 ditutup dengan bukti penerimaan | M3 menumpuk bug di dua lapisan bila M1 belum stabil |
| ADR-0007 berstatus Diterima | menentukan bagaimana surface ditempel |
| Supervisor stabil 2 jam tanpa restart paksa | M3 menambah satu lapisan lifecycle lagi |
| Guest Agent punya `launchApp` dan `stopApp` | M3 memperluasnya, bukan memulai dari nol |

## 2. Yang dibangun

`WindowBridge` adalah **system app** di guest yang memegang `SurfaceControl` dan
`ActivityTaskManager`. Satu task = satu surface = satu jendela host. Sengaja tidak memakai
hook framework (pendekatan B ditolak di dokumen desain §1) dan tidak memakai XWayland-style
redirection.

| Komponen | Tanggung jawab | Crate/modul |
|---|---|---|
| `WindowBridge` (guest) | daftar task, ambil surface, laporkan perubahan | `guest/window-bridge` |
| `TaskRegistry` (host) | peta `taskId` → jendela host | `serapis-shell::tasks` |
| `WindowCommand` | `create`, `resize`, `focus`, `close` | `serapis-agent-protocol::window` |
| Sinkronisasi lifecycle | `onStop`/`onResume` ↔ fokus dan visibilitas jendela | `serapis-supervisor` |

## 3. Daftar tugas

| # | Tugas | Perkiraan | Bukti selesai |
|---|---|---|---|
| 1 | Prototipe `WindowBridge`: satu task, satu surface, satu jendela | 2 mgg | satu app tampil di jendela terpisah |
| 2 | `TaskRegistry` + pembuatan jendela dinamis di `eframe` | 1 mgg | tiga app = tiga jendela |
| 3 | Sinkronisasi fokus ↔ `onResume` | 1 mgg | app yang difokuskan menerima input |
| 4 | Resize dan DPI per jendela | 1 mgg | window snap tidak merusak layout app |
| 5 | Penutupan jendela = `stopApp`, bukan `kill` proses | 3 hari | task hilang dari `app list --json` |
| 6 | Notifikasi: satu app, satu ikon taskbar | 1 mgg | ikon taskbar berbeda per app |
| 7 | Uji stres: 8 jendela, 30 menit | 1 mgg | tidak ada kebocoran surface di `dumpsys SurfaceFlinger` |
| 8 | Penerimaan M3 | 3 hari | berkas bukti |

## 4. Syarat keluar

| Gate | Syarat |
|---|---|
| Tiga jendela | tiga app terbuka bersamaan, masing-masing bisa di-snap |
| Lifecycle | menutup jendela memanggil `onStop` di guest, bukan mematikan VM |
| Fokus | keyboard masuk ke jendela yang difokuskan, tanpa event nyasar |
| Stabilitas | 8 jendela selama 30 menit tanpa kebocoran surface |
| Tidak ada regresi | uji penerimaan M1 tetap lulus |

## 5. Pertanyaan yang harus dijawab prototipe

1. Apakah `SurfaceControl` bisa menyerahkan surface task yang **sudah berjalan** tanpa
   me-restart activity? Bila tidak, M3 butuh `launchApp` ulang per jendela dan itu harus
   ditulis sebagai keterbatasan.
2. Apakah satu surface bisa ditampilkan di dua jendela host (mis. layar utama dan sekunder)?
3. Berapa biaya memori per jendela tambahan?

Jawaban dicatat di berkas bukti prototipe sebelum tugas 2 dimulai.

## 6. Risiko

| Risiko | Dampak | Mitigasi |
|---|---|---|
| `SurfaceControl` adalah API internal yang berubah antar versi | M3 rapuh | pin ke satu build image; uji ulang saat build naik |
| IME di jendela ganda | input tidak sampai ke app yang benar | uji sebelum tugas 4 |
| Sinkronisasi lifecycle salah | app berhenti saat jendela lain difokuskan | tes kontrak `onStop`/`onResume` |

## 7. Riwayat revisi

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Garis besar awal | menandai ketergantungan pada ADR-0007 |
