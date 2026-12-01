# Serapis

**Android Compatibility Layer for Windows and Linux** — desain teknis

**Tanggal:** 2026-12-01
**Status:** Draf v0.7 — Seksi 1–4 selesai; keputusan proyek ditetapkan (§9.9, §9.10); kanal kontrol dan snapshot direvisi setelah riset prior art ([ADR-0004](../adr/0004-hvc-control-channel.md), [ADR-0005](../adr/0005-snapshot-as-separate-mode.md)); lima pertanyaan teknis ditutup (§7.1); rencana eksekusi M0–M5 tersedia di [docs/plans/](../plans/) dengan gate yang ditulis sebelum pengukuran
**Pendekatan terpilih:** C — satu VM ringan untuk kedua OS
**Logo:** `assets/brand/serapis-lockup.svg` · `assets/brand/serapis-symbol.svg` (putih + `#3DDC84`, dirancang untuk latar gelap)

---

## 0. Ringkasan

Membangun lapisan yang memungkinkan APK Android berjalan sebagai aplikasi desktop di
Windows 11 x64 dan Linux x64, dengan overhead minimal dan integrasi jendela native.

**Bukan** proyek reimplementasi framework ala Wine. Sebabnya bukan preferensi teknis,
melainkan target: aplikasi komersial membutuhkan Google Play Services asli, yang berarti
AOSP asli harus dijalankan, bukan ditiru.

### Keputusan yang sudah dikunci

| # | Keputusan | Alasan |
|---|---|---|
| D1 | Jalankan AOSP asli di VM, bukan reimplementasi framework | Play Services tidak bisa ditiru |
| D2 | crosvm sebagai hypervisor, di balik trait yang bisa ditukar | Apache-2.0, dipakai ARCVM & Android Emulator |
| D3 | gfxstream untuk grafis | terbukti (ARCVM), Apache-2.0 |
| D4 | v1 = satu jendela; per-app window di M3 | hindari framework hacking di iterasi pertama |
| D5 | Networking = user-mode NAT (slirp) | tanpa admin/UAC, tanpa driver TAP; **belum terpenuhi di Linux**: slirp bawaan crosvm hanya Windows, `--net` butuh TAP (lihat [referensi flag](../reference/crosvm-flags.md) §5) |
| D6 | Play Services di luar v1, sebagai varian image | implikasi legal berbeda dari proyek inti |
| D7 | v1 x86_64-saja | translator ARM proprietary |
| D8 | Pakai image AOSP prebuilt sampai M5, **hanya untuk pengembangan lokal** | build dari source = 200 GB, 4–8 jam/siklus; distribusi tetap butuh build sendiri (§9.4) |
| D9 | Pengguna pertama: **developer**, lalu pengguna biasa | M1 butuh jembatan developer; M2 turun prioritas (ADR-0003) |
| D10 | **Gratis**, tanpa tier berbayar | tidak ada lisensi komersial; biaya CDN image ditanggung maintainer |
| D11 | **BYO-Play tidak ada di v1**; dievaluasi setelah M5 | jalur kritis bebas risiko hukum (§9.10) |
| D12 | Kanal kontrol = virtio-console `hvc` bernomor tetap, bukan vsock | vsock butuh `/dev/vhost-vsock`, tidak ada di Windows ([ADR-0004](../adr/0004-hvc-control-channel.md)) |
| D13 | Snapshot = mode terpisah (`guest_swiftshader`, tanpa virtio-fs) | Cuttlefish dan crosvm tidak mendukung snapshot dengan grafis akselerasi ([ADR-0005](../adr/0005-snapshot-as-separate-mode.md)) |

---

## 1. Arsitektur & Komponen

Tiga proses terpisah, dihubungkan protokol sempit — bukan FFI berlapis. Ini yang
memungkinkan Windows dan Linux berbagi mayoritas kode, dan membuat kegagalan di satu
lapisan tidak meruntuhkan yang lain.

Rancangan ini tidak dimulai dari nol: sembilan proyek Android yang sudah ada dibaca sumber
primernya, dan bagian yang terbukti dipakai ulang. Daftar ambil beserta biayanya ada di
[riset prior art](../research/2026-12-01-prior-art.md).

```
┌─────────────────────────────────────────────────────────────┐
│  HOST (Windows 11 / Linux)                                  │
│                                                             │
│  ┌──────────────┐   ┌──────────────────────────────────┐    │
│  │  Shell / UI  │──▶│  VM Supervisor (Rust)            │    │
│  │  launcher,   │   │  · hypervisor backend adapter    │    │
│  │  settings,   │◀──│  · image provisioning            │    │
│  │  window mgr  │   │  · siklus hidup, doze            │    │
│  └──────┬───────┘   └───────┬──────────────────────────┘    │
│         │                   │                               │
│         │  gfxstream surface│  hvc RPC                      │
│         ▼                   ▼                               │
│  ┌─────────────────────────────────────────────┐            │
│  │  Guest: AOSP 15 (x86_64) + GKI kernel       │            │
│  │  · SurfaceFlinger (gfxstream → host GPU)    │            │
│  │  · Guest Agent: launch/list/resize/clip     │            │
│  │  · (M3) WindowBridge: 1 task = 1 surface    │            │
│  └─────────────────────────────────────────────┘            │
└─────────────────────────────────────────────────────────────┘
```

### Komponen

| # | Komponen | Bahasa | Peran | Risiko |
|---|---|---|---|---|
| 1 | Shell | Rust + egui/Tauri | daftar app, launcher, settings, manajemen jendela | rendah |
| 2 | VM Supervisor | Rust | bungkus crosvm; `trait Hypervisor { Kvm, Whpx }` | **tinggi** di Windows |
| 3 | Guest Agent | Kotlin (system app) | RPC via `hvc3`: launch, list, resize, clipboard, file-open | sedang |
| 4 | Image AOSP | AOSP 15 + GKI kernel 6.1 | guest userspace + virtio driver | sedang |
| 5 | GPU path | gfxstream (GLES/Vulkan) | render guest ke GPU host | **tertinggi** |
| 6 | I/O bridge | Rust | `virtio-fs` (`--shared-dir`, Linux/Android saja), `--virtio-snd`, `virtio-input`, jaringan (`slirp` bawaan hanya Windows via broker; Linux menunggu ADR M0) | sedang |

### Keputusan kunci

- **Hypervisor di balik trait.** Linux pakai KVM (matang, "Tested upstream: yes"). Windows
  pakai WHPX, yang ditandai "Tested upstream: no" pada dokumentasi crosvm — jadi dianggap
  **belum terbukti** dan divalidasi di M0, bukan diasumsikan setara KVM.
  Fallback Windows = QEMU embedded, tanpa mengubah lapisan lain.
- **Windowing dua tahap.** M1 = satu jendela besar berisi desktop Android freeform
  (cara Waydroid). M3 = per-app window via hook `WindowBridge`. Jangan dicampur.
- **Cold boot adalah jalur default; snapshot adalah mode terpisah.** Snapshot hanya sah pada
  grafis perangkat lunak dan tanpa berbagi berkas, karena crosvm dan Cuttlefish tidak
  mendukungnya pada grafis akselerasi ([ADR-0005](../adr/0005-snapshot-as-separate-mode.md)).
  Doze (idle 3 menit → pause vCPU, 7 menit → mati) tidak terhalang batasan ini.
- **Dua bidang kendali, dua transport.** Kendali VMM memakai `crosvm_control`; kendali guest
  memakai `hvc3` yang dimultipleks
  ([ADR-0004](../adr/0004-hvc-control-channel.md)). Tidak ada vsock di jalur wajib.
- **Batas memori guest bersifat wajib**, bukan opsional: memcg (Linux) / job object
  (Windows). Tanpa ini guest OOM akan men-swap host sampai mati, dan itu tidak bisa
  diperbaiki di level tes.

### Asumsi (dikonfirmasi pengguna)

1. Solo developer, proyek sampingan.
2. Target x86_64 saja di v1; ARM64 Windows tidak didukung.
3. Windows 11 + Linux x64 keduanya harus jalan di v1.
4. Nama produk tidak memakai kata "Android" (trademark).

---

## 2. Roadmap & Kriteria Selesai

Prinsip: setiap milestone menghasilkan sesuatu yang bisa dilihat dan diukur, dan yang
paling berisiko dikerjakan paling awal. Tidak ada milestone "membangun infrastruktur".

| M | Nama | Durasi | Bukti |
|---|---|---|---|
| M0 | Feasibility spike | 1–2 mgg | Android home screen tampil di jendela host |
| M1 | Single-window MVP | 8–10 mgg | APK → install → jalan → audio → tutup, di dua OS |
| M2 | Google layer (opsional) | 2–3 mgg | Play Store bisa install satu app |
| M3 | Per-app windows | 6–8 mgg | 3 app = 3 jendela native, bisa di-snap |
| M4 | Backend container Linux | 4 mgg | app sama, overhead CPU lebih rendah |
| M5 | Distribusi | 3–4 mgg | installer jalan di mesin bersih |

Total ≈ 5 bulan (M0–M1–M5) sampai 9 bulan (lengkap), part-time.

**Urutan eksekusi:** M0 → M1 → M3 → M4 → M5. Nomor milestone tidak berubah agar rujukan
tetap stabil, tetapi **M2 tidak berada di jalur kritis**. Sesuai D9 (developer lebih dulu),
Play Services tidak dibutuhkan pengguna utama; M2 dikerjakan hanya bila ada permintaan
nyata, atau setelah M5.

### M0 — Feasibility spike

Dua asumsi paling rapuh harus dibunuh sebelum kode produksi.

1. Boot GKI kernel + initramfs minimal di crosvm/KVM → validasi toolchain.
2. Boot image AOSP `aosp_x86_64` userdebug headless, `adb` ke guest (**terblokir sejak 2026-12-01** sampai ADR jaringan selesai, karena `--net slirp` tidak ada pada pin crosvm `80376d9`), `am start` → validasi guest.
3. `screencap` → buktikan SurfaceFlinger hidup.
4. Ulangi 1–3 di crosvm/WHPX (Windows 11) → **titik paling berbahaya**.
5. Surface gfxstream → jendela host; ukur fps app GLES.
6. Validasi dua bidang kendali: `hvc3` untuk RPC agent dan `crosvm_control` untuk
   pause/resume. Keduanya harus hidup di KVM dan WHPX, tanpa vsock.

**Kriteria mati:**
- WHPX gagal boot dalam 5 hari kerja → backend Windows pindah ke QEMU. Tanpa tawar.
- gfxstream gagal embed di Windows dalam 5 hari → v1 **Linux-only**, Windows jadi v1.5.

### M1 — Single-window MVP

Isi: Shell (daftar + install APK), supervisor lifecycle, satu jendela host, mapping
mouse/keyboard→touch, audio `--virtio-snd`, clipboard dua arah, file picker (`virtio-fs`
di Linux; Windows menunggu mekanisme transfer alternatif karena `--shared-dir` hanya
Linux/Android), profil perangkat, dan kontrak CLI/API.

Tiga kontrak ditetapkan **sebelum** kode M1 ditulis, karena ketiganya mahal diubah:

| Kontrak | Berkas | Sumber ide |
|---|---|---|
| Properti boot + kanal `hvc` | [boot-properties](../reference/boot-properties.md) | redroid, Cuttlefish |
| Permukaan CLI | [cli](../reference/cli.md) | Waydroid |
| Kosakata API kontrol | [control-api](../reference/control-api.md) | Android Emulator, scrcpy |

Snapshot **tidak** termasuk M1. Ia bergantung pada mode grafis perangkat lunak dan
mematikan virtio-fs, sehingga tidak bisa hidup bersama fitur utama M1
([ADR-0005](../adr/0005-snapshot-as-separate-mode.md)).

**Jembatan developer** (konsekuensi D9): `adb connect` ke guest lewat loopback, streaming
`logcat` ke terminal host, reinstall APK cepat tanpa reboot guest, dan satu perintah CLI
untuk install + launch + ambil screenshot. Tanpa ini, developer tetap harus menutup jendela,
membuka Android Studio, dan memakai emulator — yang berarti Serapis tidak dipakai.

**Definisi selesai (semua wajib):**
- Install APK dari file manager host → muncul → klik → jalan, di Windows 11 x64 dan Linux x64.
- Cold boot sampai layar pertama < 15 detik; RAM idle < 3 GB.
- Satu app open-source + satu app komersial non-Play (mis. Telegram APK dari situs resmi)
  tampil benar dan bisa diinteraksi.
- Tutup jendela → doze, bukan mati; buka lagi < 1 detik (pause vCPU, bukan restore snapshot).
- `serapis app install --reinstall` + `serapis app shot` bekerja tanpa membuka UI.

### M3 — Per-app windows

Tambah `WindowBridge` di guest (system app, akses `SurfaceControl` + `ActivityTaskManager`).
Satu task = satu surface = satu jendela host. Lifecycle jendela host ↔ `onStop/onResume`.
Sengaja setelah M1 stabil: kalau tidak, bug menumpuk di dua lapisan sekaligus.

### Yang eksplisit TIDAK dibangun

| Tidak dibangun | Alasan |
|---|---|
| Hypervisor sendiri | crosvm sudah ada |
| Driver GPU sendiri | gfxstream sudah ada |
| Translator ARM→x86 | libhoudini/libndk proprietary; v1 x86_64-only |
| Reimplementasi framework | pendekatan B, ditolak |
| Distribusi ulang Play Store/GApps | masalah legal |
| Dukungan ARM64 Windows | menunggu M1 lulus |

### Risiko terurut

1. gfxstream di Windows — memblokir segalanya. Dimiliki M0.
2. Kematangan crosvm/WHPX — memblokir Windows. Dimiliki M0, fallback QEMU.
3. Ukuran image & waktu build — memblokir iterasi. Dimiliki M0 (prebuilt).
4. Play Integrity — memblokir app banking. Diterima, tanpa mitigasi.
5. Windowing per-app — memblokir M3 saja.

---

## 3. Alur Data & State Machine

### 3.1 Cold start / resume

```
Shell → Supervisor.start(profile, mode)
  ├─ mode = snapshot? (hanya profil gpu_mode=guest, virtio-fs dimatikan)
  │    ├─ cocok? (skema snapshot + hash image + hash kernel + hash konfigurasi)
  │    │     ya  → crosvm run(--restore=<dir>) → READY
  │    │     tdk → snapshot dibuang, jatuh ke cold boot
  ▼
  cold boot: crosvm run(kernel, image, --gpu backend=gfxstream, hvc0..hvc4)
             → handshake agent di hvc3 (< 2 s, maks 3 percobaan)
             → tunggu event boot_completed di hvc4
             → READY
```

Snapshot tidak pernah menjadi jalur default; ia hanya dipakai bila profil dan mode
kompatibel. Angka "resume 3 detik" dihapus karena tidak dapat dijanjikan.
Bila kelak dipakai, biayanya juga harus diukur: direktori snapshot berisi seluruh RAM guest.

### 3.2 Launch app

```
Shell klik ikon
  → Supervisor.launch(pkg) → RPC di hvc3 → GuestAgent
  → am start -n pkg/activity
  → task masuk list, surface dibuat
  → surface handle dikirim balik via hvc3
  → host embed surface ke jendela (v1: satu jendela besar)
```

### 3.3 Frame path

```
App → Skia → SurfaceFlinger → gfxstream → shared memory → host GPU → window
```

Tidak ada encode/decode video di jalur ini. Kalau ada, itu tanda gfxstream gagal dan
sedang fallback ke streaming `screencap`.

### 3.4 State machine supervisor

```
Unprovisioned ──▶ Provisioning ──▶ Cold ──▶ Booting ──▶ Ready
                       │                                  │  ▲
                       ▼                                  ▼  │
                     Failed ◀── Restarting ◀── Dozing ──────┘
                       │
                       └──▶ ShuttingDown ──▶ Cold
```

Setiap state punya konsekuensi UI eksplisit. Tidak boleh ada state "loading" tanpa
progress dan tanpa jalan keluar.

| State | UI host | Timeout |
|---|---|---|
| Provisioning | progress byte + tombol batal | 30 mnt → Failed |
| Booting | splash + log ringkas | 90 s → Restarting |
| Ready | jendela app | — |
| Dozing | jendela hilang, tray tetap | 7 mnt → ShuttingDown |
| Failed | pesan spesifik + "Salin diagnostik" | — |

---

## 4. Penanganan Error

**Prinsip tunggal:** VM tidak pernah boleh membuat UI host macet. Supervisor berjalan
di proses/thread terpisah; setiap RPC punya timeout; kalau lewat, UI menampilkan
"Android tidak merespons" + tombol restart, bukan spinner abadi.

| Kategori | Contoh | Penanganan |
|---|---|---|
| Lingkungan | Hyper-V/WHPX mati, `/dev/kvm` tidak ada | dideteksi saat **install**, bukan saat launch; pesan berisi perintah persis |
| Provisioning | download putus, checksum beda, disk penuh | resumable + SHA-256 + retry backoff + cek disk sebelum mulai |
| Boot gagal | kernel panic, system_server mati | serial console + `dmesg`; auto-retry **sekali**, lalu Failed + bundle |
| GPU | gfxstream init gagal | rantai fallback gfxstream → virgl → software + banner peringatan |
| Snapshot basi | image di-update | skema/hash mismatch → snapshot dibuang → cold boot; tidak pernah restore lintas versi |
| Snapshot diminta pada mode akselerasi | pengguna menyalakan snapshot dengan gfxstream | ditolak sebelum VM jalan, kode keluar 5, pesan menyebut mode yang kompatibel |
| App crash | app crash di guest | Android yang menangani; supervisor tidak ikut mati |
| Guest hang | system_server hang | watchdog heartbeat via hvc4; 3 miss → restart guest |

### Observability

Satu `trace_id` per peluncuran, menyeberang host dan guest. Log terstruktur (JSON) via
kanal `hvc3`, kanal yang sama dengan RPC.

**Bundle diagnostik** = zip berisi log supervisor, `logcat`, `dmesg`, `eglinfo`/`vulkaninfo`
host, versi image, config hypervisor. Tombol "Salin diagnostik" di layar Failed.

---

## 5. Strategi Testing

Aturan pertama: bagian yang tidak bisa dites otomatis harus dibuat sekecil mungkin.
Karena itu protokol sempit di Seksi 1 penting — RPC berskema dites di kedua sisi secara
terpisah, sehingga mayoritas kode tidak butuh VM.

**Anggaran: ~15% total effort.** Kalau lebih murah, ada lapisan yang tidak dites.

### L0 — Test the tests (mutasi)

`cargo-mutants` pada state machine & mapping input. Target **mutation score ≥ 85%**.
Tanpa ini, "80 unit test lulus" tidak bermakna.

### L1 — Unit & property-based (tanpa VM, < 2 menit)

| Sasaran | Teknik | Invariant |
|---|---|---|
| State machine | `proptest` atas urutan event | tidak pernah `Ready` tanpa `boot_completed`; tidak keluar `Failed` tanpa restart eksplisit; tidak ada transisi ilegal |
| Mapping input | `proptest` | pointer id stabil saat drag; koordinat dalam rentang; scroll tidak NaN/negatif |
| Watchdog | `tokio::time::pause` | 3 heartbeat hilang → tepat 1 restart |
| Codec RPC | `cargo-fuzz` | frame rusak tidak panic, alokasi ≤ batas |
| Validasi snapshot | matriks skema/hash/mode | snapshot dari image lain selalu ditolak; snapshot ditolak pada `gpu_mode=host` |

### L2 — Contract test (RPC, tanpa Android)

- **Mock guest** → uji host: replay trace rekaman asli.
- **Mock host** → uji Guest Agent di JUnit dengan `am`/`dumpsys` palsu.
- **Golden fixture**: rekam trace nyata sekali, simpan, replay di CI.
- **Kompatibilitas**: Agent v2 harus lulus semua tes host v1.

### L3 — Integration & fault injection (Linux KVM, per-PR)

| Tes | Ambang |
|---|---|
| Cold boot gate | `boot_completed` dalam 15 s, p95 dari 20 boot pada mesin target |
| Doze gate | doze→ready p95 < 1 s dari 50 siklus (pause vCPU, bukan restore) |
| Leak gate | RSS tumbuh < 10% setelah 100 siklus launch/close |
| Crash recovery | `kill -9 system_server` → restart tepat sekali; gagal kedua → Failed |
| Fault injection | snapshot korup (profil snapshot) → cold boot; image terpotong → checksum gagal → re-provision; crosvm dibunuh → UI Failed, bukan hang |
| Guest hang | bekukan guest → watchdog restart < 10 s |

### L4 — Regresi tingkat aplikasi (golden + semantik)

Korpus 8 APK tetap, di-pin SHA-256, menutup jalur kode berbeda: Compose murni,
RecyclerView berat, WebView, video, background service, notifikasi, font-heavy (i18n),
app dengan Play Services.

- **Screenshot** — perceptual hash dengan mask per-region, toleransi eksplisit; gagal →
  before/after dilampirkan.
- **Semantik** — `uiautomator dump`: isi `EditText`, jumlah item list, teks tombol.
- **Interaksi** — scroll → konten berubah; tap → activity berikutnya `Displayed` di logcat.
- **Audio** — putar klip, assert frame non-zero tiba di sink host.
- **Latensi input** — timestamp sintetis vs frame stats.

### L5 — Performa & soak

- Beban GLES referensi → fps p50/p95 + jank (`dumpsys SurfaceFlinger --latency`).
- Baseline JSON di repo; CI gagal kalau regresi > 5%.
- Soak 24 jam launch/close/rotate → leak memori, fd, guest OOM.

### L6 — Matriks hardware (self-hosted, mingguan)

Windows+NVIDIA, Windows+Intel iGPU, Linux+AMD, Linux+Intel. Cron mingguan, bukan per-PR.
Termasuk tes fallback GPU: paksa renderer software → app tetap tampil **dan** banner muncul.

### Topologi CI

| Trigger | Isi | Waktu |
|---|---|---|
| Setiap PR | L1 + L2 + lint | < 15 mnt |
| Nightly | L3 + L4 + L5 (Linux KVM) | ~2 jam |
| Mingguan | L6 + soak 24 jam | — |
| Release | semua + install di mesin bersih | — |

**Catatan jujur:** GitHub-hosted Ubuntu runner punya akses `/dev/kvm`; Windows runner
tidak memberi nested virtualization andal. Jadi L3–L6 Windows **wajib self-hosted** —
mesinnya harus ada sejak M0, bukan M5.

### 5.1 GPU — tangga probe

| Probe | Menguji | Ciri gagal |
|---|---|---|
| P0 | host: `vulkaninfo`, `eglinfo`, DRM node, ekstensi kunci (`VK_KHR_external_memory_win32`, `_external_semaphore_win32`, `VK_EXT_external_memory_dma_buf`, `VK_KHR_swapchain`) | driver host tidak memenuhi syarat |
| P1 | gfxstream encoder/decoder roundtrip — tanpa VM | transport rusak |
| P2 | guest alokasi 4 tekstur, clear warna tetap, present; host baca balik | format/warna salah |
| P3 | `glReadPixels`/`vkCmdCopyImageToBuffer` dalam guest | allocator/gralloc rusak |
| P4 | `screencap` guest vs capture jendela host — harus identik | membedakan "guest render salah" vs "present salah" |
| P5 | fps p50/p95 + jank | regresi performa |

**P4 adalah probe paling berharga.** Tanpa itu, bug warna dan bug transport tampak sama.

**Keputusan arsitektur:** sediakan **mode present debug** yang menulis frame ke disk
langsung dari jalur present, bukan lewat screenshot OS. Tes jadi tidak bergantung pada
`PrintWindow`/`wlr-screencopy`, tidak terpengaruh DPI, dan jalan headless di CI.

#### Korpus render deterministik (12 adegan + PNG referensi)

papan catur + ramp gradien · teks kecil (hinting) · alpha blending bertumpuk · video YUV ·
HDR (RGBA1010102/PQ) · tekstur 8K · 2000 draw call · shader berat · siklus resize 100× ·
rotasi di tengah render · render offscreen · latar transparan + blur.

Bandingkan **byte per kanal** dengan toleransi eksplisit — SSIM saja meloloskan bug warna.

#### Matriks GPU

| Dimensi | Kasus wajib | Kenapa |
|---|---|---|
| Hybrid graphics | iGPU + dGPU, pemilihan render node | bug klasik |
| Context loss | TDR Windows (command > 2 s), GPU reset | app pulih/melapor; VM tidak mati |
| VRAM habis | alokasi sampai gagal | degradasi anggun |
| Update driver saat sesi hidup | snapshot & konteks invalid | cold boot, bukan layar hitam |
| DPI per-monitor | pindah antar monitor beda skala | render blur |
| HDR monitor | aktif/nonaktif | warna pudar |
| Linux: NVIDIA proprietary vs Mesa | dua jalur berbeda | divergensi terbesar |
| Linux: Wayland vs X11 | jalur embed berbeda | — |
| Software fallback | llvmpipe/lavapipe | korpus sama, golden longgar — buktikan terpakai |

### 5.2 Fault injection — 6 kategori

Mekanisme dibangun ke dalam binary lewat flag `--inject <fault>`. Bukan chaos tooling
eksternal — terlalu kasar dan tidak deterministik.

**1. Proses host** — `kill -9` crosvm/supervisor · supervisor dibekukan (UI harus tetap
responsif) · disk penuh saat tulis snapshot · `/dev/kvm` tak bisa diakses · kanal `hvc3`
ditutup di tengah RPC.

**2. Guest** — `kill system_server` · `kill zygote` · `kill SurfaceFlinger` · kernel panic
via sysrq · tekanan memori sampai LMK aktif · lompatan jam setelah suspend ·
satu byte image dibalik (harus tertangkap checksum saat boot).

**3. Protokol** — frame yang rusak · frame sangat besar (DoS) · permintaan launch duplikat
(idempotensi) · respons tidak berurutan · versi agent tidak cocok · agent diam total.

**4. Sumber daya** — 200 APK · 50 task · storage guest 100% · 4K + 3 jendela ·
file 50 GB via virtio-fs (harus sparse).

**5. Lingkungan** — tutup lid laptop lalu resume · WiFi→Ethernet · cabut monitor / ubah
resolusi / ubah DPI saat berjalan · Hyper-V/WSL2 dinyalakan di tengah sesi · antivirus
memblokir proses VM · VT-x dimatikan di BIOS.

**6. Batas keamanan** — virtio-fs path traversal (`../../..`) · symlink keluar folder ·
guest membanjiri `hvc3` · APK jahat memanggil jembatan host · **fuzz path resolver dan
codec RPC**.

#### Matriks pemulihan (setiap baris = satu tes)

| Hasil diharapkan | Contoh fault |
|---|---|
| Retry transparan | respons RPC hilang sekali |
| Error terlihat + tombol retry | provisioning gagal, disk penuh |
| Restart otomatis sekali, lalu Failed | system_server mati dua kali |
| Fatal + diagnostik | kernel panic |
| Harus tetap responsif | supervisor freeze, guest hang |

#### Uji konvergensi

Nightly 2 jam: fault acak pada interval acak. Assertion tunggal: **sistem kembali ke
state yang diketahui dalam < 30 detik**.

### 5.3 Subsystem lain

#### Audio

| Observasi | Cara ukur | Ambang |
|---|---|---|
| Bit-exact loopback | sine sweep WAV; tangkap di sink host; bandingkan sumber | tangkap swap kanal, truncation, salah sample-rate |
| Drift | tone 440 Hz 10 menit; sampel masuk vs keluar | xrun = 0, drift < 1 ms/menit |
| Latensi | timestamp tulis guest vs capture host | gaming p95 < 100 ms |
| Format | 44.1k/48k/96k, mono/stereo/5.1, s16/float, **guest 48k → device 44.1k** | semua lulus |
| Ganti device | cabut headphone saat memutar | tidak crash, ikut pindah |
| Suspend | resume saat BT headset aktif | tersambung lagi |

Fault wajib: host **tanpa kartu suara** → `--virtio-snd backend=null` (bukan `--audio null`,
yang tidak ada di crosvm `80376d9`), tetap boot dengan status terlihat. Di Windows,
`--virtio-snd backend=winaudio` diterima parser (`device_virtio_snd/src/sys/windows.rs:72`)
meski teks bantuan hanya mencantumkan `null,file,[cras]`.

Backend per OS sudah tersedia di crosvm dan tidak perlu ditulis: Linux memakai CRAS atau
ALSA/PulseAudio, Windows memakai crate `win_audio` yang berbicara langsung ke Windows Core
Audio (`IAudioClient`, `IAudioRenderClient`, `IAudioCaptureClient`) di dalam proses crosvm.
Tidak ada daemon audio terpisah. Rinciannya di
[penutupan pertanyaan terbuka §4](../research/2026-12-01-open-questions.md).

#### Input & IME

Bagian tersulit bukan mouse, melainkan **IME**: keyboard Android hidup di guest, keyboard
fisik host punya layout sendiri.

Golden input trace · latensi p95 · **non-ASCII (`é`, `中文`, emoji, dead keys)** ·
layout mismatch host AZERTY vs `KeyCharacterMap` guest · paste berformat & gambar ·
pemetaan sentuh (drag = scroll vs seleksi, dua jari = pinch, pen pressure, klik kanan =
back) · long-press, double-tap timing, drag keluar jendela.

Fault: fokus hilang saat drag · DPI berubah saat drag · keyboard dicabut · guest tidak ack.

#### Storage (virtio-fs)

> **Catatan keterbatasan (2026-12-01):** pada pin crosvm `80376d9`, `--shared-dir` hanya
> tersedia di `cfg(any(target_os = "android", target_os = "linux"))` dan ditolak parser
> Windows (`Unrecognized argument: --shared-dir`). Target perilaku Windows di bawah
> tetap menjadi syarat produk, tetapi implementasinya di Windows memerlukan mekanisme
> berbagi berkas lain (atau backend hypervisor/virtio-fs terpisah) dan tidak otomatis
> tersedia lewat flag crosvm.

Dua arah · nama Unicode (NFC/NFD, emoji, RTL) · **tabrakan case `A.txt`/`a.txt` di
Windows** (perilaku harus terdefinisi + dites) · sparse 50 GB (delta disk host < 100 MB) ·
mmap read/write · inotify (didukung atau tidak — keduanya valid, asal dites) ·
throughput > 50% baseline host · guest 100% penuh → gagal dengan pesan jelas.

Fault: folder host dihapus saat ter-mount · permission berubah · file di-lock ·
host disk penuh · share berupa network drive.

#### Jaringan

| Observasi | Kenapa penting |
|---|---|
| Captive portal | Android `NetworkMonitor` memanggil `connectivitycheck.gstatic.com` dan butuh **204**; salah → guest mengira offline |
| MTU | ketidakcocokan → *hang* pada paket besar, bukan error ("download macet di 90%") |
| Matriks | DNS, TCP, UDP, **QUIC**, IPv6 |
| Push/FCM | butuh TCP panjang + keepalive; uji 30 menit |
| Clock | NTP diblokir NAT → set waktu dari host saat boot; uji DST |
| Throughput | > 70% host |

Fault: tanpa jaringan (offline **tidak boleh** memblokir boot) · DNS hijack · host
IPv6-only · ganti jaringan saat unduh.

Didokumentasikan **tidak didukung**: app VPN (butuh TUN), inbound server.

#### Keamanan

Model ancaman: `APK tak dipercaya → kernel guest → virtio → supervisor host → file host`.

| Tes | Kelas kerentanan |
|---|---|
| Fuzz path resolver virtio-fs | path traversal / symlink escape |
| Fuzz codec RPC + batas ukuran frame | DoS, panic |
| TOCTOU pada file bersama | race saat validasi path |
| Guest membanjiri `hvc3` | kelaparan sumber daya host |
| **APK memicu `ACTION_VIEW` ke host** | vektor paling berbahaya; wajib konfirmasi eksplisit |
| Integritas update | image & kernel bertanda tangan; tolak unsigned |
| Supply chain | crosvm/gfxstream di-pin by hash, vendored |

### 5.4 Ringkasan metrik diagnostik

| Subsistem | Metrik tunggal paling diagnostik |
|---|---|
| Grafis | selisih byte per kanal, P4 (guest vs host) |
| Audio | xrun count + drift ppm |
| Input | p95 latensi + karakter hasil IME |
| Storage | delta disk untuk file 50 GB |
| Jaringan | hasil captive-portal probe |
| Ketahanan | waktu konvergensi setelah fault acak |

---

## 6. Persyaratan Turunan

Muncul sebagai konsekuensi desain dan tes, bukan fitur yang diminta:

| # | Persyaratan | Asal |
|---|---|---|
| R1 | Batas memori keras untuk guest (memcg / job object) | uji tekanan memori |
| R2 | Mode present debug: frame ditulis dari jalur present | probe P4 & CI headless |
| R3 | Sink audio `null` yang tidak menggagalkan boot | CI tanpa kartu suara |
| R4 | Flag `--inject <fault>` di binary | fault injection deterministik |
| R5 | Checksum & tanda tangan image | fault gambar korup |
| R6 | Snapshot hanya pada profil kompatibel, terikat skema + hash image+kernel+config | snapshot basi, snapshot pada mode akselerasi |
| R14 | Tidak ada vsock di jalur wajib; kontrol lewat `hvc3` dan `crosvm_control` | M0 harus lulus di KVM dan WHPX |
| R15 | Nomor kanal `hvc` adalah kontrak yang tidak berubah antar rilis | tes kontrak kanal |
| R16 | Cold boot < 15 s menjadi angka yang diukur, bukan diasumsikan | gerbang L3 |
| R17 | `serapis app shot` dan `--json` wajib ada di M1 | CI tanpa UI |
| R7 | Klasifikasi setiap fault ke satu dari 5 hasil pemulihan | matriks pemulihan |
| R8 | Konfirmasi eksplisit untuk intent guest → host | vektor `ACTION_VIEW` |
| R9 | `cargo xtask gpu-probe` | diagnosa GPU |

---

## 7. Item Terbuka

Belum dirancang — Seksi 4:

1. **Lisensi & kepatuhan** — crosvm/gfxstream/AOSP (Apache-2.0), kernel (GPLv2),
   kewajiban publish source, NOTICE/atribusi.
2. **Google layer** — MindTheGapps/OpenGApps sebagai redistribusi APK proprietary;
   jalur sah untuk Play Services; jalur registrasi device uncertified.
3. **Trademark "Android"** + CDD/CTS.
4. **Model distribusi** — installer Windows, Flatpak/AppImage, unduh image saat
   pertama jalan.
5. **Model bisnis / open source posture** — GPLv3 pada komponen yang mungkin dipakai
   ulang (mis. Waydroid) dan implikasi copyleft.
6. **Kebijakan update** — kanal image, rollback, kompatibilitas snapshot.

### 7.1 Pertanyaan teknis: status penutupan

Lima pertanyaan dari [riset prior art §6](../research/2026-12-01-prior-art.md) sudah ditinjau.
Jawaban lengkap beserta mutu buktinya ada di
[penutupan pertanyaan terbuka](../research/2026-12-01-open-questions.md).

| # | Pertanyaan | Status | Yang tersisa |
|---|---|---|---|
| 1 | Apakah gfxstream bekerja di crosvm + WHPX? | **Belum ada bukti** di satu arah pun | M0 harus melaporkan hipotesis kegagalan mana yang terjadi (A–D), bukan "tidak jalan" |
| 2 | Berapa biaya snapshot image Android 15? | **Turunan**: dump RAM ≈ ukuran RAM; total 4–10 GB adalah perkiraan | ukur di M4 bila crosvm mendukung grafis akselerasi |
| 3 | Apakah artefak CI AOSP boleh didistribusikan ulang? | **Selesai**: jangan. Dasar = kewajiban GPL kernel, bukan ToS yang belum terbukti | build sendiri untuk M5 |
| 4 | Apakah audio crosvm punya backend di Windows? | **Selesai**: ya, `win_audio` + Windows Core Audio, di dalam proses crosvm; capture juga ada | audit lisensi r8brain sebelum M5 |
| 5 | Berapa latensi input-ke-frame di Windows? | **Belum terukur**: 25–60 ms adalah hipotesis | ukur p50/p95/max di M0 dengan pembanding emulator |

---

## 8. Riwayat

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Draf awal, Seksi 1–3 |
| 2026-12-01 | Seksi 3 diperdalam: strategi tes 6 lapis + fault injection |
| 2026-12-01 | Seksi 3.5–3.11: GPU probe ladder, matriks GPU, audio/input/storage/jaringan/keamanan |
---

## 9. Seksi 4 — Lisensi, Kepatuhan, Distribusi

> Menggantikan daftar "Item Terbuka" di §7. Setiap poin di §7 dijawab di sini.

### 9.1 Matriks lisensi komponen

| Komponen | Lisensi | Kewajiban | Risiko |
|---|---|---|---|
| AOSP (framework, ART, bionic, init, SurfaceFlinger) | **tidak seragam** — mayoritas Apache-2.0, sebagian BSD/MIT, sedikit GPL | pertahankan NOTICE + atribusi per file; boleh dimodifikasi & didistribusikan | rendah |
| Kernel GKI | GPL-2.0-**only** | publikasikan source + config + patch; sediakan skrip build | sedang |
| crosvm | BSD-3-Clause | atribusi | rendah |
| gfxstream | Apache-2.0 | NOTICE | rendah |
| Mesa / venus | MIT | atribusi | rendah |
| QEMU (fallback Windows) | GPL-2.0 | source + penawaran tertulis; **hindari linkage in-process** | **tinggi** jika salah integrasi |
| Waydroid (M4) | GPL-3.0 | copyleft penuh atas turunan | **tinggi** jika kode disalin |
| crate Rust | MIT/Apache-2.0 ganda | atribusi | rendah |
| r8brain (DLL resampler audio, Windows) | lisensi r8brain — **harus diaudit sebelum M5** | DLL ikut paket rilis; catat di NOTICE | rendah, belum diperiksa |
| Image AOSP prebuilt | ikut lisensi per file | sama seperti AOSP | rendah |
| Logo Serapis (kepala Bugdroid) | CC BY 3.0 | atribusi + tautan lisensi + penandaan perubahan (lihat `ATTRIBUTION.md`) | rendah |
| **GApps (MindTheGapps/OpenGApps)** | **tidak ada lisensi yang memberi hak redistribusi** | tidak ada | **terlarang** |
| **Play Store** | proprietary + ToS | — | **terlarang** untuk redistribusi |
| **Widevine** | proprietary, lisensi per device | — | tidak bisa disertakan |
| **libhoudini / libndk_translation** | proprietary | — | tidak bisa disertakan |

Catatan penting: **AOSP bukan satu lisensi.** Setiap file membawa header sendiri. Aturan praktis: kepatuhan dinilai per file, bukan per repo. Ini yang membuat "AOSP itu Apache-2.0" menjadi penyederhanaan yang berbahaya.

### 9.2 Tiga zona risiko

| Zona | Isi | Aturan |
|---|---|---|
| **Aman** | AOSP, crosvm, gfxstream, Mesa, crate Rust | distribusi bebas; cukup atribusi & NOTICE |
| **Wajib patuh** | kernel GPL-2.0, QEMU GPL-2.0, Waydroid GPL-3.0 | source wajib tersedia; **proses terpisah, bukan linkage** |
| **Terlarang untuk didistribusikan** | GApps, Play Store, Widevine, translator ARM | jangan pernah masuk paket unduhan |

GPL-2.0 pada kernel tidak "menular" ke ART/bionic karena keduanya proses userspace terpisah — batas yang sama yang membuat Android sendiri legal. Tetapi **memodifikasi kernel lalu menyembunyikan patch-nya adalah pelanggaran**, dan itu satu-satunya bagian proyek ini yang benar-benar berisiko.

### 9.3 Keputusan hukum (L1–L8)

| # | Keputusan | Konsekuensi |
|---|---|---|
| L1 | **Tidak pernah mendistribusikan GApps.** Image inti bebas Google. Varian "BYO-Play" dibuat **oleh pengguna** dengan skrip yang disediakan | menghilangkan risiko copyright terbesar |
| L2 | Kernel source + config + patch dipublikasikan di repo yang sama, dengan skrip build reproducible | memenuhi GPL-2.0 |
| L3 | QEMU dan Waydroid dijalankan sebagai **proses terpisah** dengan IPC, tidak di-link | menghindari pertanyaan derivative work |
| L4 | Produk tidak memakai kata "Android" di nama; deskripsi memakai bentuk nominatif ("menjalankan aplikasi Android") | trademark Google |
| L5 | Image, kernel, dan installer bertanda tangan; tolak unsigned | integritas update |
| L6 | Fitur yang tidak didukung (banking/Integrity, VPN, Widevine L1) dinyatakan eksplisit di UI dan FAQ | mengurangi klaim & keluhan |
| L7 | Tidak ada telemetri. Play Services hanya aktif jika pengguna memilih varian BYO | privasi |
| L8 | Patch ke crosvm/gfxstream di-upstream-kan | mengurangi beban maintenance, bukan sekadar sopan santun |

L8 bukan urusan hukum tapi operasional: fork jangka panjang dari proyek yang aktif berarti Anda memikul divergensi selamanya. Upstream lebih murah.

### 9.4 Distribusi

**Windows**

| Keputusan | Pilihan | Alasan |
|---|---|---|
| Format | MSI atau installer kustom | MSIX menyulitkan instalasi komponen VM & driver-less config |
| Signing | sertifikat code signing (OV cukup, EV lebih cepat) | SmartScreen memblokir unsigned |
| Privilege | UAC **hanya saat enable fitur Windows Hypervisor Platform**; setelah itu user-level | pengalaman instalasi |
| Ukuran | installer < 50 MB, image diunduh saat pertama jalan | hindari unduhan 3 GB di awal |

Pemeriksaan prasyarat harus di depan, bukan saat launch: Hyper-V/WHPX aktif, VT-x di BIOS, virtualisasi tidak dimatikan oleh antivirus.

**Linux**

| Format | v1? | Catatan |
|---|---|---|
| .deb / .rpm | ✅ | akses `/dev/kvm` langsung; paling sedikit gesekan |
| AppImage | ✅ | tanpa instalasi, cocok untuk uji coba |
| Flatpak | ⏳ ditunda | sandbox memblokir `/dev/kvm`; butuh `--device=all` yang justru melemahkan sandbox |

**Pengiriman image**

- Ukuran 1,5–3 GB. Unduhan resumable, verifikasi SHA-256 **dan** tanda tangan ed25519.
- Delta update (bsdiff/zstd) agar update bulanan tidak berarti 3 GB lagi.
- Ekspektasi di-set di UI: "unduh sekali, ±2 GB".

### 9.5 Update & pemeliharaan — biaya yang paling sering diabaikan

Android mengeluarkan **bulletin keamanan bulanan**. Menjadi pemilik lapisan kompatibilitas berarti menjadi pemilik tanggung jawab patch: setiap bulan image harus di-rebuild, diuji, dan dirilis. Dengan image prebuilt, itu **±1 hari kerja per bulan**. Ini bukan opsional; tanpanya produk Anda menjadi basis serangan yang menua.

| Kanal | Isi | Rollback |
|---|---|---|
| stable | diuji penuh, mingguan | simpan 1 image sebelumnya |
| beta | nightly | — |

Matriks kompatibilitas **supervisor ↔ kernel ↔ image** harus eksplisit dan diuji (R6). Update image yang mengubah ABI kernel wajib menolak supervisor lama, bukan crash.

### 9.6 Privasi

- Tidak ada telemetri. Tidak ada analytics SDK.
- Data pengguna (file, clipboard, akun) tetap lokal. Clipboard dua arah didokumentasikan sebagai fitur yang bisa dimatikan.
- Jika pengguna memilih varian BYO-Play, data mengalir ke Google atas pilihan mereka — dinyatakan di UI, bukan disembunyikan.
- Kebijakan privasi singkat wajib ada sebelum rilis publik, karena aplikasi ini melihat file pribadi.

### 9.7 Wajib dikonsultasikan ke pengacara (jangan diputuskan sendiri)

1. **GApps** — bahkan skrip "pengguna membuat sendiri" punya nuansa di yurisdiksi tertentu.
2. **Paten codec** — H.264/HEVC punya pool paten terpisah dari lisensi kode. Ini alasan R10 di bawah.
3. **Trademark** — batas "nominative fair use" berbeda antar negara.
4. **Distribusi di Uni Eropa** — kewajiban konsumen & GDPR jika ada akun/telemetri.

### 9.8 Persyaratan turunan tambahan

| # | Persyaratan | Asal |
|---|---|---|
| R10 | Decode video di-offload ke codec hardware host (virtio-video), bukan codec software AOSP | paten + performa |
| R11 | Image inti bebas Google; varian BYO-Play dibuat pengguna lewat skrip | L1 |
| R12 | Kernel source + config + skrip build dipublikasikan | L2 |
| R13 | Matriks kompatibilitas supervisor/kernel/image ditegakkan saat startup | 9.5 |

R10 menarik: ia menyelesaikan tiga masalah sekaligus — beban CPU, kualitas video, dan eksposur paten codec software.

### 9.9 Keputusan proyek (ditetapkan 2026-12-01)

| Keputusan | Nilai | Konsekuensi |
|---|---|---|
| Lisensi proyek | **Apache-2.0** | lihat [ADR-0002](../adr/0002-license-apache-2.0.md) |
| Monetisasi | **Gratis** | tidak ada lisensi komersial dan tidak ada tier berbayar; biaya CDN image ditanggung maintainer |
| Target pengguna pertama | **Developer**, lalu pengguna biasa | lihat [ADR-0003](../adr/0003-developer-first.md); M1 mendapat jembatan developer, M2 turun prioritas |
| Jalur BYO-Play | **A untuk v1** — murni bebas-Google; opsi B dievaluasi setelah M5 | lihat §9.10 |

### 9.10 Keputusan: jalur BYO-Play

**Definisi.** BYO-Play (*Bring Your Own Play*) berarti proyek tidak pernah mendistribusikan
komponen Google. Image yang diunduh murni AOSP. Pengguna yang menginginkan aplikasi
komersial menambahkan Play Services sendiri, di mesinnya sendiri, memakai skrip yang
disediakan proyek.

**Kenapa ini keputusan, bukan detail.** Play Services dan Play Store adalah milik Google
dan tidak ada lisensi yang memberi hak redistribusi. Menyertakannya di installer adalah
pelanggaran hak cipta (lihat §9.1). Tetapi tanpa Play Services, aplikasi komersial tidak
berjalan — jadi pilihan ini menentukan siapa yang bisa memakai Serapis.

| Opsi | Yang diunduh pengguna | App komersial | Risiko hukum |
|---|---|---|---|
| **A. Murni bebas-Google** | AOSP bersih | tidak | nol |
| **B. Skrip BYO-Play** | AOSP bersih + skrip; pengguna menjalankannya sendiri | ya, setelah langkah tambahan | rendah–menengah |
| **C. GApps di installer** | AOSP + Google | ya | **pelanggaran — ditolak L1** |

**Keputusan (2026-12-01): A untuk v1**, dengan B ditinjau setelah M5. Alasannya mengikuti
D9: developer menguji APK-nya sendiri dan tidak membutuhkan Play Store. Menunda B menjaga
jalur kritis bebas dari risiko hukum selama fase yang paling tidak pasti. B dapat
ditambahkan belakangan sebagai skrip terpisah tanpa mengubah arsitektur.

Konsekuensi yang diterima: selama v1, aplikasi yang bergantung pada Play Services
(WhatsApp, Instagram, aplikasi marketplace) **tidak akan berjalan**. Ini dinyatakan di UI
dan FAQ, sesuai L6 — bukan ditemukan pengguna sendiri. Bila B diadopsi kemudian, ia masuk
sebagai varian image terpisah, bukan sebagai bagian dari image inti, dan tidak pernah
menjadi berkas yang diunduh dari server proyek.

---

## 10. Riwayat (lanjutan)

| Tanggal | Perubahan |
|---|---|
| 2026-12-01 | Seksi 4: matriks lisensi, zona risiko, L1–L8, distribusi, kebijakan update, privasi, R10–R13 |
| 2026-12-01 | **v0.3:** §9.9 ditetapkan (Apache-2.0, gratis, developer lebih dulu); §9.10 membuka pertanyaan BYO-Play; urutan eksekusi M0→M1→M3→M4→M5; M1 mendapat jembatan developer |
| 2026-12-01 | **v0.4:** §9.10 ditetapkan — v1 murni bebas-Google, opsi BYO-Play ditinjau setelah M5. Tidak ada keputusan proyek yang tersisa terbuka |
| 2026-12-01 | **v0.5:** riset prior art sembilan proyek; kanal kontrol pindah ke `hvc` (ADR-0004); snapshot jadi mode terpisah (ADR-0005); kontrak cli/API/properti boot/profil ditetapkan; R14–R17 |
| 2026-12-01 | **v0.6:** §7.1 ditutup — audio Windows terverifikasi (`win_audio`, Core Audio, capture ada), redistribusi artefak CI AOSP dinyatakan terlarang atas dasar GPL kernel, ukuran snapshot diturunkan bukan dikutip, latensi tetap hipotesis; r8brain masuk matriks lisensi §9.1 |
| 2026-12-01 | **v0.7:** rencana eksekusi M0–M5 ditulis di `docs/plans/` (M0/M1 rinci, M2–M5 garis besar); shell memakai egui ([ADR-0006](../adr/0006-shell-egui.md)); kepemilikan jendela guest diputuskan di M1 ([ADR-0007](../adr/0007-window-ownership.md)); kerangka workspace dan CI dasar ditambahkan |
