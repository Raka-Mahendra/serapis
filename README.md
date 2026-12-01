<p align="center">
  <img src="serapis-lockup.svg" width="420" alt="Serapis">
</p>

<h1 align="center">Serapis</h1>

<p align="center"><strong>Android Compatibility Layer for Windows and Linux</strong></p>

<p align="center">Menjalankan APK sebagai aplikasi desktop — tanpa emulator penuh, tanpa reimplementasi framework.</p>

> **Status: desain.** Belum ada kode. Spesifikasi teknis lengkap ada di
> [`docs/design/2026-12-01-serapis-design.md`](docs/design/2026-12-01-serapis-design.md).

---

## Ringkas

Serapis menjalankan aplikasi Android sebagai jendela native di Windows 11 dan Linux x64,
dengan satu basis kode. Guest-nya adalah **AOSP asli** di dalam VM ringan, bukan tiruan —
karena aplikasi komersial membutuhkan Google Play Services yang tidak mungkin direplikasi.

## Kenapa bukan "Wine untuk Android"

Wine bisa ada karena Win32 adalah kontrak API yang sempit, stabil, dan terdokumentasi.
Android tidak punya kontrak seperti itu: aplikasi berbicara ke seluruh OS — framework Java,
Binder, bionic libc, SurfaceFlinger, dan layanan Google. Mereimplementasi semuanya setara
membangun ulang Android, dan hasilnya tetap tidak bisa menjalankan aplikasi komersial.

Karena itu Serapis memilih jalan yang terbukti: **jalankan Android yang sebenarnya,
secepat mungkin.** Yang kami bangun adalah lapisan integrasi — jendela, input, audio,
file, jaringan, dan manajemen siklus hidup.

## Arsitektur

```
        HOST (Windows 11 / Linux)                    GUEST (AOSP 15 x86_64)
┌──────────────────────────────────┐        ┌──────────────────────────────────┐
│  Shell / UI                      │        │  Guest Agent      SurfaceFlinger │
│      │                           │        │      │                   │       │
│  VM Supervisor ──── vsock RPC ───┼────────┼──────┘                   │       │
│      │                           │        │                          │       │
│      └──── crosvm (KVM / WHPX) ──┼────────┼── gfxstream ─────────────┘       │
└──────────────────────────────────┘        └──────────────────────────────────┘
             │                                                │
        host GPU ◀──────────── shared memory ──────────────────┘
```

| Komponen | Peran |
|---|---|
| **Shell** | daftar aplikasi, launcher, pengaturan, manajemen jendela |
| **VM Supervisor** | membungkus crosvm; backend hypervisor bisa ditukar (KVM / WHPX / QEMU) |
| **Guest Agent** | system app di dalam AOSP; launch, resize, clipboard, intent |
| **gfxstream** | render guest langsung ke GPU host — tanpa encode video |
| **virtio-fs / snd / input / slirp** | file, audio, input, jaringan tanpa admin |

## Prinsip

1. **Protokol sempit, bukan FFI berlapis.** Kode host dan guest berkomunikasi lewat RPC
   berskema, sehingga mayoritas kode bisa dites tanpa VM.
2. **VM tidak pernah boleh membekukan UI host.** Setiap panggilan punya timeout; gagal
   berarti pesan jelas, bukan spinner abadi.
3. **Reuse, jangan bangun ulang.** crosvm (BSD-3), gfxstream (Apache-2.0), AOSP
   (per-file). Tidak ada hypervisor atau driver GPU buatan sendiri.
4. **Risiko paling besar dikerjakan paling awal.** Grafis di Windows adalah satu-satunya
   hal yang bisa membatalkan proyek — karena itu jadi pekerjaan pertama, bukan terakhir.
5. **Tidak ada telemetri.**

## Roadmap

| M | Nama | Bukti |
|---|---|---|
| **M0** | Feasibility spike | Android home screen tampil di jendela host |
| **M1** | Single-window MVP | APK → install → jalan → audio → tutup, di dua OS |
| **M2** | Google layer (opsional) | Play Store bisa install satu aplikasi |
| **M3** | Per-app windows | 3 aplikasi = 3 jendela native, bisa di-snap |
| **M4** | Container backend Linux | aplikasi sama, overhead CPU lebih rendah |
| **M5** | Distribusi | installer jalan di mesin bersih |

M0 punya **kriteria mati** yang sudah ditetapkan lebih dulu — kalau crosvm/WHPX tidak
bisa boot dalam 5 hari kerja, backend Windows pindah ke QEMU; kalau gfxstream tidak bisa
di-embed, v1 dirilis Linux-only. Keputusan itu diambil sebelum emosi terlibat.

## Yang tidak dibangun

Hypervisor sendiri · driver GPU sendiri · translator ARM→x86 · reimplementasi framework ·
distribusi ulang Play Store/GApps · dukungan ARM64 Windows di v1.

## Batasan yang diterima

| Batasan | Sebab |
|---|---|
| Aplikasi banking tidak jalan | Play Integrity butuh attestation hardware — tidak tersedia di VM mana pun, termasuk WSA resmi Microsoft |
| Widevine L1 tidak tersedia | lisensi per-device, proprietary |
| Aplikasi VPN tidak didukung | butuh TUN, bertentangan dengan user-mode NAT |
| v1 hanya x86_64 | translator ARM proprietary |

Batasan ini dinyatakan di UI dan FAQ, bukan ditemukan pengguna sendiri.

## Dokumen

| Dokumen | Isi |
|---|---|
| [Desain teknis](docs/design/2026-12-01-serapis-design.md) | arsitektur, roadmap, strategi tes, lisensi & distribusi |
| [Atribusi](ATTRIBUTION.md) | CC BY 3.0 untuk kepala Bugdroid, rincian perubahan, batasan merek dagang |

## Brand

| Berkas | Penggunaan |
|---|---|
| `serapis-lockup.svg` | simbol + wordmark; header, splash, materi pemasaran |
| `serapis-symbol.svg` | simbol saja; ikon aplikasi, favicon, avatar |

Palet: putih `#FFFFFF` dan hijau `#3DDC84`. Kedua berkas dirancang untuk **latar gelap** —
di latar terang simbolnya akan hilang. Varian gelap belum ada.

> **Catatan legal:** simbol memuat kepala Bugdroid, yang merupakan trademark Google.
> Menggunakannya sebagai penanda kompatibilitas umumnya dapat diterima, tetapi
> memakainya sebagai identitas produk berisiko menyiratkan afiliasi. Sesuai keputusan
> L4 di dokumen desain §9.3, pertimbangkan varian yang hanya memakai tanduk Apis untuk
> rilis publik.

Kepala Bugdroid digunakan di bawah **CC BY 3.0**. Atribusi lengkap, rincian perubahan,
dan batasan merek dagang ada di [`ATTRIBUTION.md`](ATTRIBUTION.md).

## Lisensi

Belum ditentukan — lihat §9.9 dokumen desain. Komponen pihak ketiga tetap tunduk pada
lisensinya masing-masing: crosvm (BSD-3-Clause), gfxstream (Apache-2.0), AOSP (per-file),
kernel Linux (GPL-2.0-only).

## Keputusan yang masih terbuka

1. Lisensi proyek sendiri: open source (GPL-3.0 / Apache-2.0) atau closed.
2. Monetisasi: gratis, donasi, atau berbayar.
3. Menyediakan jalur "BYO-Play" sama sekali, atau murni bebas-Google.
4. Target pengguna pertama: pengguna biasa atau developer.