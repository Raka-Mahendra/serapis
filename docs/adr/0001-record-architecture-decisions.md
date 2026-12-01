# 0001 — Mencatat keputusan arsitektur

- **Tanggal:** 2026-12-01
- **Status:** Diterima

## Konteks

Proyek ini akan menghadapi keputusan yang mahal untuk dibalik: memilih hypervisor,
menentukan batas antara host dan guest, memilih cara distribusi, dan menetapkan postur
lisensi. Tanpa catatan, alasan di balik keputusan itu hilang dalam beberapa bulan, dan
diskusi yang sama diulang oleh kontributor baru — atau lebih buruk, keputusan lama
dibalik tanpa menyadari konsekuensinya.

Dokumen desain (`docs/design/`) menjelaskan sistem sebagaimana adanya. Ia tidak dirancang
untuk menampung riwayat alternatif yang sudah ditolak.

## Keputusan

Setiap keputusan arsitektural, legal, atau proses yang signifikan dicatat sebagai satu
berkas ADR di `docs/adr/`, bernomor urut, dengan tiga bagian: **Konteks**, **Keputusan**,
**Konsekuensi**.

ADR tidak pernah dihapus. Keputusan yang berubah menghasilkan ADR baru berstatus
`Menggantikan 000N`, dan ADR lama berubah status menjadi `Digantikan oleh 000M`.

ADR ditulis dalam bahasa yang sama dengan dokumen desain (Indonesia), singkat, dan
menyebutkan alternatif yang ditolak beserta alasannya.

## Konsekuensi

- Riwayat "mengapa" tetap terbaca meskipun kode berubah total.
- Kontributor baru dapat memahami batasan tanpa harus mewawancarai maintainer.
- Menambah beban kecil pada setiap keputusan besar — itu memang tujuannya: memaksa
  keputusan diambil secara sadar, bukan sebagai efek samping.
- Sebagian keputusan yang sudah tertuang di dokumen desain (D1–D8, L1–L8) tidak
  diduplikasi di sini. ADR dibuat ketika ada pertimbangan yang tidak tertampung di sana.
