# 0007 — Kepemilikan jendela guest di M1

- **Tanggal:** 2026-12-01
- **Status:** **Diusulkan** — diputuskan pada Tugas 10 M1, dengan hasil pengukuran
- **Terkait:** [ADR-0006](0006-shell-egui.md)

## Konteks

Dokumen desain menetapkan "satu jendela host berisi surface guest", tetapi tidak menetapkan
siapa yang memiliki jendela itu. Perbedaan ini bukan detail: ia menentukan berapa kali frame
disalin, bagaimana IME bekerja, dan apakah kode yang sama bisa jalan di X11, Wayland, dan
Windows.

Yang tersedia hari ini:

| Jalur | Mekanisme | Biaya |
|---|---|---|
| A. Reparenting | crosvm membuat jendela sendiri; Shell memanggil `SetParent` (Win32) atau `XReparentWindow` (X11) | nol salinan; rapuh pada fokus, z-order, dan IME |
| B. Wayland | crosvm menjadi klien Wayland; Shell menjadi kompositor minimal (`smithay`) | nol salinan; Shell harus menjadi kompositor |
| C. Tekstur | crosvm merender ke buffer bersama; Shell mengunggahnya sebagai tekstur `egui` | satu salinan per frame; paling portabel |

Jalur B bergantung pada backend display crosvm yang tersedia untuk fitur `gfxstream` — itu
**belum diverifikasi** dan harus diperiksa dari `crosvm run --help` sebelum dipertimbangkan
serius.

## Keputusan yang akan diambil

Diputuskan di Tugas 10 M1 setelah spike 3 hari pada jalur A dan C, dengan bukti:

1. latensi tambahan p95 (target: ≤ 8 ms di atas jalur langsung),
2. apakah jendela menempel benar pada resize dan multi-monitor,
3. apakah keyboard dan IME sampai ke guest tanpa kehilangan event,
4. jumlah kode platform-specific yang dibutuhkan.

Aturan pemilihan: **A dipakai bila menempel tanpa kehilangan event keyboard**; bila tidak,
C. B hanya dipertimbangkan bila backend Wayland crosvm terbukti ada dan A gagal.

## Konsekuensi sampai keputusan diambil

- `serapis-shell` tidak boleh mengimpor API jendela platform-specific sebelum ADR ini
  berstatus Diterima.
- Jalur frame di dokumen desain §3.3 tetap berlaku; yang belum diputuskan hanya titik akhir
  present, bukan jalur render.
- Bila hasilnya C, angka latensi M0 (sisi guest) tidak lagi menjadi gambaran penuh dan harus
  ditambah biaya salinan yang terukur.
