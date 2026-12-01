# Penutupan lima pertanyaan terbuka

Status: riset selesai. Tanggal: 2026-12-01.
Menggantikan tabel §7.1 pada dokumen desain.

Setiap jawaban diberi **mutu bukti**, karena "kami kira" dan "kode sumber menyatakan" tidak
boleh terlihat sama di dokumen.

| Mutu | Arti |
|---|---|
| **Terverifikasi** | dibaca langsung dari kode sumber atau dokumentasi resmi |
| **Turunan** | konsekuensi aritmetika atau arsitektur dari fakta terverifikasi; tidak ada sumber yang menyebut angkanya |
| **Perkiraan** | belum ada data; angka adalah hipotesis yang harus diukur |
| **Belum ada bukti** | tidak ada sumber apa pun, baik yang mendukung maupun membantah |

## 1. Apakah gfxstream berjalan di crosvm + WHPX?

**Jawaban: belum ada bukti, di satu arah maupun yang lain.**

| Klaim | Mutu | Dasar |
|---|---|---|
| Fitur `whpx`, `gfxstream`, dan `audio` ada di build crosvm; `win_audio` adalah dependensi workspace | Terverifikasi | `Cargo.toml` crosvm mendefinisikan feature `gfxstream`, `whpx`, dan `audio`, serta mendaftarkan `win_audio` sebagai path dependency |
| WHPX belum diuji upstream | Terverifikasi | halaman hypervisor crosvm: WHPX "Tested upstream: no" |
| Pengembangan aktif gfxstream berpusat di Linux/KVM (Cuttlefish, ARCVM) | Turunan | semua integrasi publik gfxstream yang ditemukan dirujuk ke KVM |
| Dukungan display dan shared memory Windows tertinggal | Perkiraan | tidak ada sumber yang menyatakannya; ini inferensi dari status pengujian |
| Boot Android dengan gfxstream di WHPX belum pernah divalidasi publik | Terverifikasi (negatif) | tidak ada dokumentasi, CI, atau laporan yang ditemukan |

**Yang berubah:** tidak ada keputusan. M0 tetap titik paling berbahaya, dan kriteria matinya
(5 hari kerja → QEMU atau Linux-only) tetap berlaku.

**Yang ditambahkan:** daftar kegagalan yang harus dibedakan M0, karena "gfxstream gagal"
adalah diagnosis yang terlalu kasar untuk ditindaklanjuti:

| # | Hipotesis kegagalan | Cara membedakan |
|---|---|---|
| A | crosvm tidak bisa membuat konteks rutabaga di WHPX | log inisialisasi rutabaga sebelum guest boot |
| B | Konteks dibuat, tetapi pemetaan memori bersama gagal | `--gpu` gagal dengan error mapping, bukan error context |
| C | Konteks dan memori berhasil, present ke jendela tidak | guest render normal, `screencap` benar, jendela host hitam |
| D | Semua berhasil tetapi performa tidak dapat dipakai | fps terukur < 15 pada app GLES sederhana |

A, B, dan C adalah kegagalan yang berbeda dengan biaya perbaikan yang berbeda. M0 harus
melaporkan yang mana, bukan sekadar "tidak jalan".

## 2. Berapa biaya snapshot image Android 15?

**Jawaban: ukuran didominasi dump RAM, dan itu aritmetika, bukan pengukuran.**

| Komponen | Perkiraan | Mutu | Dasar |
|---|---|---|---|
| Dump RAM guest | ≈ `memory_mb` profil | Turunan | snapshot menyimpan isi RAM guest; 3 GB profil → ~3 GB, 6 GB → ~6 GB |
| Overlay disk (userdata) | 0,5–2 GB setelah boot bersih | Perkiraan | tidak ada sumber; bergantung pada aktivitas guest |
| Base image | 3–4 GB | Perkiraan | ukuran image AOSP x86_64 userdata/super |
| **Total** | **≈ 4–10 GB** | Perkiraan gabungan | rentang, bukan angka |

Catatan penting: klaim "Android 15 membutuhkan penyimpanan minimal X" **tidak** mendukung
angka snapshot. Itu persyaratan penyimpanan perangkat, bukan ukuran dump VM. Angka di atas
diturunkan dari ukuran RAM, bukan dari sumber.

**Yang berubah:** ambang kelayakan. Snapshot hanya dipertahankan sebagai fitur bila, saat
diukur di M4:

1. ukuran total ≤ 1,5 × RAM profil, dan
2. restore < 5 detik pada SSD, dan
3. tidak memerlukan mode grafis perangkat lunak — **syarat ketiga tidak terpenuhi hari ini**
   ([ADR-0005](../adr/0005-snapshot-as-separate-mode.md))

Karena syarat 3 sudah gagal, snapshot tetap berada di luar jalur kritis. Angka 1 dan 2
dicatat supaya bila crosvm kelak mendukungnya, keputusannya tidak perlu dimulai dari nol.

## 3. Apakah artefak CI AOSP boleh didistribusikan ulang?

**Jawaban: jangan. Kesimpulannya benar, tetapi dasarnya harus dinyatakan dengan jujur.**

| Klaim | Mutu | Dasar |
|---|---|---|
| Artefak build AOSP membundel biner kernel di bawah GPL-2.0-only | Terverifikasi | AOSP menyatakan patch kernel di bawah GPLv2 dengan system exception |
| Redistribusi biner GPL mewajibkan sumber yang sesuai | Terverifikasi | syarat copyleft GPL |
| Ketentuan layanan `ci.android.com` melarang redistribusi pihak ketiga | **Belum terverifikasi** | tidak ditemukan pernyataan eksplisit; yang ada hanya konteks "untuk pengujian pengembang" |
| Build sendiri wajib untuk M5 | Turunan | konsekuensi dari dua baris pertama, bukan dari ToS |

**Yang berubah:** tidak ada. D8 sudah dibatasi ke pengembangan lokal.

**Yang dikoreksi:** jangan mengutip ketentuan layanan CI sebagai dasar. Dasar yang bisa
dipertahankan adalah kewajiban GPL atas kernel dan fakta bahwa build CI tidak menyertakan
sumber yang sesuai. Argumen itu berdiri sendiri tanpa perlu klaim ToS yang belum terbukti.

## 4. Apakah audio crosvm punya backend di Windows?

**Jawaban: ya, dan sudah ada di dalam crosvm — tanpa daemon eksternal.**

Ini satu-satunya pertanyaan dari lima yang jawabannya **membatalkan asumsi yang saya tulis**,
dan arahnya menguntungkan.

| Klaim | Mutu | Dasar |
|---|---|---|
| crosvm punya crate `win_audio` khusus Windows | Terverifikasi | `win_audio/` di repositori crosvm, lisensi BSD-3-Clause |
| Backend-nya Windows Core Audio, bukan CRAS/ALSA | Terverifikasi | `win_audio_impl/mod.rs` memakai `IMMDeviceEnumerator`, `IAudioClient`, `IAudioRenderClient` |
| Audio **capture** juga diimplementasikan | Terverifikasi | `WinAudioCapturer`, `IAudioCaptureClient`, `CaptureResamplerBuffer` |
| Perlu daemon audio terpisah di Windows | **Salah** — tidak perlu | semuanya di dalam proses crosvm |
| Capture belum didukung | **Salah** — sudah didukung, termasuk resampler | kode di atas |

**Yang berubah:** audio Windows tidak lagi berisiko. Yang tadinya diperkirakan "mungkin
butuh server audio sendiri" ternyata sudah selesai di upstream. Konsekuensinya:

- Item riset "apakah ada server audio Windows" ditutup, bukan dipindah ke M4.
- Audio bisa masuk M1 di kedua OS; tidak ada pekerjaan backend audio yang perlu ditulis.
- **Risiko baru yang lebih kecil tetapi nyata:** `win_audio/build.rs` mengunduh DLL prebuilt
  (`r8Brain.dll`, `ucrtbased.dll`, `vcruntime140d.dll`) saat build. Ini berarti build
  Windows butuh jaringan dan versi prebuilt yang di-pin, dan paket rilis harus membawa DLL
  tersebut. Lisensi r8brain harus masuk matriks lisensi §9.1 sebelum distribusi M5.

## 5. Berapa latensi input-ke-frame di Windows?

**Jawaban: belum diketahui. Rentang 25–60 ms adalah hipotesis, bukan hasil ukur.**

| Klaim | Mutu | Dasar |
|---|---|---|
| Tidak ada tolok ukur publik untuk crosvm + WHPX + Android | Terverifikasi (negatif) | tidak ditemukan |
| gfxstream menghindari penalti encode/decode video | Terverifikasi | arsitektur gfxstream: perintah GPU diteruskan, bukan frame video |
| Latensi didominasi sinkronisasi SurfaceFlinger ↔ DWM | Perkiraan | inferensi arsitektur |
| 25–60 ms pada 60 Hz | Perkiraan | tidak ada pengukuran |
| Software rendering 80–150 ms | Perkiraan | tidak ada pengukuran |

**Yang berubah:** tidak ada keputusan, tetapi metodologi pengukuran ditetapkan sekarang
supaya angkanya tidak bisa "disesuaikan" setelah terlihat:

- Ukur di M0 dengan probe P4 (timestamp tulis guest vs present host), bukan dengan
  stopwatch.
- Sertakan tiga angka, bukan satu: **p50, p95, dan max** dari 1000 event.
- Bandingkan terhadap pembanding yang sama-sama diukur: `adb shell input tap` pada emulator
  resmi di mesin yang sama. Tanpa pembanding, angka absolut tidak bermakna.
- Software rendering dilaporkan terpisah dan tidak pernah dipakai untuk klaim kesiapan.

## Ringkasan perubahan dokumen

| Dokumen | Perubahan |
|---|---|
| Dokumen desain §7.1 | tabel diganti status penutupan, dengan mutu bukti |
| Dokumen desain §5.3 (Audio) | catatan bahwa Windows memakai Core Audio di dalam crosvm |
| Dokumen desain §9.1 | r8brain masuk daftar lisensi yang harus diaudit |
| CHANGELOG | entri Unreleased |
