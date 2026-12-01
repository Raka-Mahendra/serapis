<p align="center">
  <img src="assets/brand/serapis-lockup.svg" width="420" alt="Serapis">
</p>

<h1 align="center">Serapis</h1>

<p align="center"><strong>Android Compatibility Layer for Windows and Linux</strong></p>

<p align="center">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue"></a>
  <img alt="Status: M0 siap" src="https://img.shields.io/badge/status-M0%20siap-blueviolet">
  <img alt="Platforms: Windows, Linux" src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-lightgrey">
</p>

<p align="center">Menjalankan aplikasi Android sebagai jendela native di Windows 11 dan Linux x64, dengan satu basis kode.</p>

> [!IMPORTANT]
> **Tahap proyek: siap masuk M0.** Spesifikasi selesai, kontrak referensi ditulis, dan
> kerangka workspace sudah ada — belum ada aplikasi yang bisa dijalankan. Langkah berikutnya
> adalah feasibility spike M0, yang bisa membatalkan asumsi grafis di Windows. Rencana per
> milestone ada di [docs/plans/](docs/plans/).

## Daftar isi

- [Apa itu Serapis](#apa-itu-serapis)
- [Kenapa bukan "Wine untuk Android"](#kenapa-bukan-wine-untuk-android)
- [Arsitektur](#arsitektur)
- [Prinsip](#prinsip)
- [Roadmap](#roadmap)
- [Yang tidak dibangun](#yang-tidak-dibangun)
- [Batasan yang diterima](#batasan-yang-diterima)
- [Struktur repositori](#struktur-repositori)
- [Dokumentasi](#dokumentasi)
- [Berkontribusi](#berkontribusi)
- [Keamanan](#keamanan)
- [Lisensi](#lisensi)
- [Atribusi](#atribusi)

## Apa itu Serapis

Serapis menjalankan APK sebagai aplikasi desktop: satu jendela, ikon di taskbar, input
mouse dan keyboard, audio, clipboard, dan akses file — tanpa perlu membuka emulator
Android penuh.

Audiens pertama adalah **developer** yang ingin menguji APK-nya di luar emulator, lalu
pengguna biasa setelah v1 stabil ([ADR-0003](docs/adr/0003-developer-first.md)).

Guest-nya adalah **AOSP asli** di dalam VM ringan, bukan tiruan. Alasannya ada di bagian
berikutnya.

## Kenapa bukan "Wine untuk Android"

Wine bisa ada karena Win32 adalah kontrak API yang sempit, stabil, dan terdokumentasi.
Aplikasi Windows berbicara ke sekumpulan DLL dengan permukaan yang terbatas.

Android tidak punya kontrak seperti itu. Aplikasi berbicara ke seluruh OS:

| Lapisan | Isi |
|---|---|
| Java/Kotlin (DEX) | framework `android.*`, ribuan kelas, berubah tiap versi |
| IPC | Binder + puluhan system service |
| Native | `.so` yang di-link ke **bionic libc**, bukan glibc |
| Grafis/audio | SurfaceFlinger, gralloc, EGL/GLES, AAudio |
| Layanan | Google Play Services, FCM, Play Integrity |

Mereimplementasi semuanya setara membangun ulang Android — dan hasilnya tetap tidak bisa
menjalankan aplikasi komersial, karena Play Services tidak bisa ditiru.

Karena itu Serapis memilih jalan yang terbukti: **jalankan Android yang sebenarnya,
secepat mungkin.** Yang dibangun adalah lapisan integrasi — jendela, input, audio, file,
jaringan, dan manajemen siklus hidup.

## Arsitektur

```
        HOST (Windows 11 / Linux)                    GUEST (AOSP 15 x86_64)
┌──────────────────────────────────┐        ┌──────────────────────────────────┐
│  Shell / UI                      │        │  Guest Agent      SurfaceFlinger │
│      │                           │        │      │                   │       │
│  VM Supervisor ──── hvc RPC ──────┼────────┼──────┘                   │       │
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
| **virtio-fs / snd / input / NAT** | file (`virtio-fs` Linux saja pada pin crosvm saat ini), audio (`--virtio-snd`), input, jaringan (ADR dari M0) |
| **hvc0–hvc4** | kanal virtio-console: kernel log, logcat, RPC, event |

Kanal kontrol memakai virtio-console yang dimultipleks, bukan vsock — vsock di crosvm
mengandaikan `/dev/vhost-vsock` di host, yang tidak ada di Windows
([ADR-0004](docs/adr/0004-hvc-control-channel.md)).

Detail lengkap, termasuk state machine dan alur data, ada di
[dokumen desain](docs/design/2026-12-01-serapis-design.md).

## Prinsip

1. **Protokol sempit, bukan FFI berlapis.** Host dan guest berkomunikasi lewat RPC
   berskema, sehingga mayoritas kode bisa dites tanpa VM.
2. **VM tidak pernah boleh membekukan UI host.** Setiap panggilan punya timeout; gagal
   berarti pesan jelas, bukan spinner abadi.
3. **Reuse, jangan bangun ulang.** crosvm (BSD-3), gfxstream (Apache-2.0), AOSP
   (per-berkas). Tidak ada hypervisor atau driver GPU buatan sendiri.
4. **Risiko terbesar dikerjakan paling awal.** Grafis di Windows adalah satu-satunya hal
   yang bisa membatalkan proyek — karena itu jadi pekerjaan pertama, bukan terakhir.
5. **Tidak ada telemetri.**
6. **Ukur, jangan asumsikan.** Angka seperti "resume 3 detik" hanya boleh muncul setelah
   diukur. Kalau sumber primer menyatakan sebuah fitur belum didukung, ia tidak masuk
   rencana sebelum ada bukti sebaliknya.

## Roadmap

| M | Nama | Bukti |
|---|---|---|
| **M0** | Feasibility spike | Android home screen tampil di jendela host |
| **M1** | Single-window MVP | APK → install → jalan → audio → tutup, di dua OS |
| **M2** | Google layer (opsional) | Play Store bisa install satu aplikasi |
| **M3** | Per-app windows | 3 aplikasi = 3 jendela native, bisa di-snap |
| **M4** | Container backend Linux | aplikasi sama, overhead CPU lebih rendah |
| **M5** | Distribusi | installer jalan di mesin bersih |

**Urutan eksekusi:** M0 → M1 → M3 → M4 → M5. M2 (Google layer) tidak berada di jalur
kritis — developer menguji APK-nya sendiri dan tidak membutuhkan Play Store.

M0 punya **kriteria mati** yang ditetapkan lebih dulu: kalau crosvm/WHPX tidak bisa boot
dalam 5 hari kerja, backend Windows pindah ke QEMU; kalau gfxstream tidak bisa di-embed,
v1 dirilis Linux-only. Keputusan itu diambil sebelum emosi terlibat — rinciannya di
[dokumen desain §2](docs/design/2026-12-01-serapis-design.md).

Rencana yang bisa dijalankan ada di [docs/plans/](docs/plans/): M0 dan M1 ditulis sampai
tingkat perintah, M2–M5 sebagai garis besar dengan gate yang sudah ditetapkan lebih dulu.

## Yang tidak dibangun

Hypervisor sendiri · driver GPU sendiri · translator ARM→x86 · reimplementasi framework ·
distribusi ulang Play Store/GApps · dukungan ARM64 Windows di v1.

## Batasan yang diterima

| Batasan | Sebab |
|---|---|
| v1 tidak menyertakan Play Services | GApps tidak boleh didistribusikan ulang; image v1 murni AOSP (§9.10) |
| Aplikasi banking tidak jalan | Play Integrity butuh attestation hardware — tidak tersedia di VM mana pun, termasuk WSA resmi Microsoft |
| Widevine L1 tidak tersedia | lisensi per-device, proprietary |
| Aplikasi VPN tidak didukung | butuh TUN, bertentangan dengan user-mode NAT |
| v1 hanya x86_64 | translator ARM proprietary |
| Snapshot hanya pada mode grafis perangkat lunak | crosvm dan Cuttlefish tidak mendukung snapshot dengan grafis akselerasi ([ADR-0005](docs/adr/0005-snapshot-as-separate-mode.md)) |

Batasan ini dinyatakan di UI dan FAQ, bukan ditemukan sendiri oleh pengguna.

## Struktur repositori

```
assets/brand/     aset identitas (SVG + PNG)
crates/           workspace Rust: hypervisor, protokol agent, dan crate M1
guest/            Guest Agent (Kotlin) — dibuat saat M1
xtask/            perintah pengembangan (docs, fmt, ci, vm-test)
docs/design/      spesifikasi teknis
docs/plans/       rencana per milestone, M0 dan M1 sampai tingkat perintah
docs/evidence/    angka mentah dan putusan gate
docs/adr/         catatan keputusan arsitektur
docs/reference/   kontrak: properti boot, CLI, API kontrol, image
docs/research/    bukti dan prior art yang mengubah keputusan
profiles/         profil perangkat (phone, tablet, desktop, snapshot)
tools/            pemeriksa dokumentasi dan probe M0
```

Crate yang ada hari ini: `serapis-hypervisor` (model `LaunchSpec` + klasifikasi hipotesis
M0), `serapis-agent-protocol` (codec bingkai `hvc`), dan `xtask`. Crate lain ditambahkan di
M1 sesuai [rencana M1](docs/plans/2026-12-01-m1-single-window.md).

## Dokumentasi

| Dokumen | Isi |
|---|---|
| [Desain teknis](docs/design/2026-12-01-serapis-design.md) | arsitektur, roadmap, strategi tes, lisensi & distribusi |
| [Rencana per milestone](docs/plans/) | langkah M0–M5, gate, dan aturan penutupan |
| [ADR](docs/adr/) | catatan keputusan yang pernah diambil |
| [Kontrak referensi](docs/reference/) | properti boot, CLI, API kontrol, image & kanal |
| [Bukti](docs/evidence/) | angka mentah dan putusan gate |
| [Profil perangkat](profiles/) | phone, tablet, desktop, snapshot |
| [Riset prior art](docs/research/2026-12-01-prior-art.md) | apa yang diambil dari sembilan proyek Android |
| [Atribusi](ATTRIBUTION.md) | CC BY 3.0 untuk kepala Bugdroid, batasan merek dagang |
| [Changelog](CHANGELOG.md) | riwayat perubahan |

## Berkontribusi

Karena proyek masih di tahap desain, kontribusi paling berguna saat ini adalah **kritik
terhadap spesifikasi** — terutama bagian yang Anda anggap keliru secara teknis atau legal.

Baca [CONTRIBUTING.md](CONTRIBUTING.md) sebelum membuka issue atau pull request. Semua
partisipasi tunduk pada [Code of Conduct](CODE_OF_CONDUCT.md).

## Keamanan

Serapis menjalankan kode tak dipercaya dan membagikan filesystem host ke dalamnya.
Laporkan kerentanan lewat [SECURITY.md](SECURITY.md) — jangan lewat issue publik.

## Keputusan proyek

| Keputusan | Nilai |
|---|---|
| Lisensi | **Apache-2.0** — [ADR-0002](docs/adr/0002-license-apache-2.0.md) |
| Monetisasi | **Gratis**, tanpa tier berbayar |
| Pengguna pertama | **Developer**, lalu pengguna biasa — [ADR-0003](docs/adr/0003-developer-first.md) |
| Jalur BYO-Play | **A untuk v1** — murni bebas-Google; opsi B ditinjau setelah M5 |

## Lisensi

[Apache License 2.0](LICENSE) — lihat juga [NOTICE](NOTICE).

Alasan pemilihan, dibandingkan dua alternatif yang paling sering dipertimbangkan:

| | Apache-2.0 (dipilih) | MIT | GPL-3.0 |
|---|---|---|---|
| Hibah paten eksplisit | ✅ §3 | ❌ | ✅ (implisit) |
| Klausa merek dagang | ✅ §6 | ❌ | ❌ |
| Boleh di-embed produk komersial | ✅ | ✅ | ❌ |
| Kompatibel dengan dependensi | ✅ BSD-3, Apache-2.0, MIT | ✅ | ✅ tetapi memaksa |

Proyek ini menyentuh grafis, codec, dan virtualisasi — wilayah dengan eksposur paten
nyata. MIT tidak memberi hibah paten sama sekali; GPL-3.0 menghalangi distro dan produk
komersial mengadopsinya. Apache-2.0 memberi keduanya tanpa biaya itu.

Catatan: kewajiban copyleft kernel Linux (GPL-2.0-only) tetap berlaku terlepas dari
lisensi proyek, dan dipenuhi lewat publikasi source + skrip build (lihat dokumen desain
§9.3).

## Atribusi

Logo Serapis memuat kepala robot Android, digunakan di bawah **CC BY 3.0**.
Atribusi lengkap, rincian perubahan, dan batasan merek dagang ada di
[ATTRIBUTION.md](ATTRIBUTION.md).
