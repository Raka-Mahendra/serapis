# Rencana M0 — Feasibility spike

> **Untuk pelaksana:** kerjakan tugas berurutan, centang kotak, dan jangan melompati tugas
> yang gagal. Setiap tugas berakhir dengan commit. Bila sebuah tugas gagal, catat hipotesis
> dan hentikan milestone itu — jangan lanjut ke tugas berikutnya di atas fondasi yang belum
> terbukti.

**Tujuan:** membuktikan atau membunuh tiga asumsi yang menopang seluruh arsitektur —
gfxstream bisa tampil di jendela host, WHPX bisa boot Android, dan kanal `hvc` benar-benar
lima perangkat terpisah di guest.

**Arsitektur:** crosvm menjalankan kernel GKI + image AOSP 15 x86_64. Host mengendalikan VM
lewat `crosvm_control` (C-ABI), guest dikendalikan lewat `hvc3`. Jalur `adb` ke guest
(**Tugas 4 terblokir** per 2026-12-01) menunggu ADR mekanisme jaringan karena `--net slirp`
tidak ada di pin `80376d9`. Tidak ada vsock ([ADR-0004](../../docs/adr/0004-hvc-control-channel.md)).

**Tech stack:** Rust 1.100 (`rust-toolchain.toml`), crosvm (di-pin), AOSP 15 image
`aosp_cf_x86_64_phone`, `adb` platform-tools, Python 3 untuk probe.

**Durasi:** 10 hari kerja. Dua kriteria mati masing-masing 5 hari kerja.

---

## 0. Prasyarat

### 0.1 Mesin Linux

| Syarat | Periksa | Bila gagal |
|---|---|---|
| `/dev/kvm` ada dan bisa dibuka | `ls -l /dev/kvm` lalu `test -r /dev/kvm && test -w /dev/kvm && echo ok` | aktifkan VT-x/AMD-V di BIOS; tambahkan pengguna ke grup `kvm` |
| RAM host ≥ 16 GB | `free -g` | turunkan `--mem` guest ke 2048 dan catat sebagai keterbatasan |
| Ruang disk ≥ 60 GB | `df -h ~` | pindahkan `run/` ke disk lain |
| `cargo`, `git`, `python3` | `cargo --version`, `python3 --version` | pasang lewat `rustup` dan paket distro |
| `adb` | `adb version` | unduh platform-tools Android |

Linux boleh berupa mesin fisik, VM, atau WSL2. WSL2 hanya sah bila
`nestedVirtualization=true` di `.wslconfig` dan `/dev/kvm` muncul; bila tidak muncul, M0
Linux **harus** dijalankan di mesin terpisah dan itu dicatat di berkas bukti.

### 0.2 Mesin Windows

| Syarat | Periksa | Bila gagal |
|---|---|---|
| Windows 11 22H2+ | `winver` | perbarui |
| Windows Hypervisor Platform aktif | `Get-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform` | `Enable-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform -All` lalu reboot |
| Virtualisasi di BIOS | Task Manager → Performance → Virtualization: **Enabled** | aktifkan di BIOS |
| Visual Studio Build Tools 2022 + beban C++ | `cl.exe` di Developer PowerShell | pasang beban "Desktop development with C++" + Windows SDK |
| LLVM (libclang) | `clang --version` | opsional untuk binary `crosvm.exe` dasar (`bindgen` hanya ada di fitur seperti `media/ffmpeg` dan `crosvm_control` memakai `cbindgen`); wajib hanya bila fitur yang menarik `bindgen` diaktifkan |
| Ruang disk ≥ 40 GB | `Get-PSDrive C` | pindahkan `target/` dan `run/` |

### 0.3 Image

Unduh dari <https://ci.android.com>, branch aktif `aosp-android-latest-release`, target
`aosp_cf_x86_64_only_phone-userdebug` (catatan: per 2026-12-01 branch `aosp-main` pada
`ci.android.com` mengembalikan `targets: null`, sehingga artefak diambil dari build
`16968706` pada `aosp-android-latest-release`):

| Berkas | Isi |
|---|---|
| `cvd-host_package.tar.gz` | binary host Cuttlefish, termasuk crosvm dan `launch_cvd` |
| `aosp_cf_x86_64_only_phone-img-*.zip` | kernel, `super.img`, `userdata.img`, `vendor_boot.img` |

**Catat build ID-nya.** Image ini hanya untuk pengembangan lokal, tidak boleh masuk kanal
distribusi (keputusan D8; alasan GPL ada di
[penutupan pertanyaan terbuka §3](../research/2026-12-01-open-questions.md)).

---

## 1. Peta berkas

| Berkas | Tugas | Isi |
|---|---|---|
| `docs/evidence/2026-12-01-m0-prerequisites.md` | 0 | hasil pemeriksaan §0 dan putusan boleh/tidak mulai |
| `docs/plans/2026-12-01-m0-linux-host.md` | 0 | kriteria host Linux dan cara bootstrap |
| `tools/m0/preflight-linux.sh` | 0 | pemeriksa host Linux, tidak mengubah sistem |
| `docs/reference/crosvm-flags.md` | 1 | flag crosvm yang benar-benar dipakai, disalin dari `--help` binary yang di-pin |
| `docs/evidence/2026-12-01-m0-linux.md` | 2–8, 12 | hasil mentah Linux |
| `docs/evidence/2026-12-01-m0-windows.md` | 9–12 | hasil mentah Windows |
| `docs/evidence/2026-12-01-m0-decision.md` | 13 | putusan gate |
| `tools/m0/crosvm_control_probe.py` | 7 | pemanggil C-ABI lewat `ctypes` |
| `tools/m0/latency.py` | 12 | pengolah `getevent` + `SurfaceFlinger --latency` |
| `run/` | semua | artefak mentah, di-ignore git |

---

## 2. Aturan pengukuran

1. Setiap angka disertai perintah yang menghasilkannya dan commit crosvm yang dipakai.
2. Setiap pengukuran dijalankan **tiga kali**; laporkan p50, p95, dan max, bukan satu angka.
3. Catat identitas mesin: CPU, RAM, GPU, versi driver.
4. Angka dari mesin lain tidak boleh ditulis sebagai angka proyek.
5. Kegagalan GPU diklasifikasikan ke **A/B/C/D** sebelum disimpulkan
   ([§1 penutupan pertanyaan terbuka](../research/2026-12-01-open-questions.md)).
6. Tidak ada angka yang ditulis setelah gate diputuskan tanpa menandainya sebagai revisi.

---

## 3. Daftar tugas

| # | Tugas | Hari | Kriteria lulus |
|---|---|---|---|
| 1 | Bekukan crosvm dan rekam flag | 0,5 | `docs/reference/crosvm-flags.md` berisi versi + flag |
| 2 | Baseline Linux dengan Cuttlefish | 1 | `launch_cvd` mencapai home screen |
| 3 | Replay argv crosvm secara manual | 1 | boot headless tanpa Cuttlefish |
| 4 | `adb` dari host (**terblokir**: `--net slirp` tidak ada) | 1 | `adb shell getprop sys.boot_completed` = `1` |
| 5 | `screencap` | 0,5 | PNG tidak kosong |
| 6 | Lima kanal `hvc` | 0,5 | `/dev/hvc0`–`/dev/hvc4` ada dan bisa ditulis |
| 7 | `crosvm_control` pause/resume | 0,5 | RPC C-ABI dijawab |
| 8 | gfxstream ke jendela, fps | 2 | app GLES tampil, fps ≥ 15 |
| 9 | Build crosvm Windows | 1 | `crosvm.exe` dihasilkan |
| 10 | Boot headless WHPX | 1 | `boot_completed` = `1` di Windows |
| 11 | gfxstream WHPX | 2 | hipotesis A/B/C/D terbukti, bukan tebakan |
| 12 | Latensi input→frame | 0,5 | p50/p95/max tercatat untuk kedua OS |
| 13 | Putusan gate | 0,5 | berkas keputusan ditulis |

Bila tugas 10 gagal dalam 5 hari kerja, backend Windows pindah ke QEMU dan tugas 11 diulang
di QEMU. Bila tugas 11 gagal dalam 5 hari kerja, v1 menjadi Linux-only.

---

### Tugas 1 — Bekukan crosvm dan rekam flag

**Berkas:**
- Buat: `docs/reference/crosvm-flags.md`
- Buat: `run/crosvm-sha.txt` (tidak masuk git)

- [x] **Langkah 1: Klon crosvm dan catat commit**

```bash
git clone https://chromium.googlesource.com/crosvm/crosvm ~/src/crosvm
cd ~/src/crosvm
git rev-parse HEAD | tee ~/serapis/run/crosvm-sha.txt
```

Catat SHA yang keluar. SHA itu masuk ke `docs/reference/crosvm-flags.md` dan ke berkas bukti.

> **Jangan memakai `chromium.googlesource.com/chromiumos/platform/crosvm`.** Repositori itu
> masih ada, tetapi `refs/heads/main`-nya membeku pada 2022-07-14 (commit `ed7d455`, "Switch
> main crosvm repo") dan `HEAD` menunjuk `refs/heads/chromeos`. Klon dari URL lama menghasilkan
> pohon 2022 tanpa `gfxstream` maupun `whpx`. URL yang benar adalah
> `https://chromium.googlesource.com/crosvm/crosvm` (cermin dari `github.com/google/crosvm`).
> Bukti: [§6 berkas prasyarat](../evidence/2026-12-01-m0-prerequisites.md).

- [x] **Langkah 2: Bangun crosvm Linux**

```bash
cd ~/src/crosvm
cargo build --release --features gfxstream
./target/release/crosvm version
```

Yang diharapkan: `crosvm 0.1.0`. **Tidak ada `--version`**; flag itu ditolak parser
(`arg parsing failed: Unrecognized argument: --version`, kode keluar 35). Bila
`--features gfxstream` gagal karena pustaka gfxstream tidak ditemukan, catat pesan galatnya
persis, lalu ulangi dengan `cargo build --release` dan tulis di berkas bukti bahwa gfxstream
belum bisa dibangun — itu temuan, bukan kegagalan administratif.

- [x] **Langkah 3: Rekam bantuan lengkap**

```bash
./target/release/crosvm run --help > ~/serapis/run/crosvm-run-help.txt
wc -l ~/serapis/run/crosvm-run-help.txt
```

- [x] **Langkah 4: Tulis `docs/reference/crosvm-flags.md`**

Berkas itu hanya memuat flag yang dipakai kode, bukan seluruh bantuan. Format:

```markdown
# Flag crosvm yang dipakai

**crosvm commit:** <SHA dari langkah 1>
**Direkam:** 2026-12-01
**Sumber:** `crosvm run --help`

| Flag | Nilai | Dipakai untuk | Catatan |
|---|---|---|---|
| `KERNEL` (posisional) | jalur | kernel GKI | argumen terakhir, bukan `--kernel` |
| `--initrd` | jalur | initramfs | |
| `--block` | `path=jalur` | `super.img` | `--disk`/`--rwdisk` sudah deprecated |
| `--params` | string | kernel cmdline | memuat `console=hvc0` |
| `--mem` | `size=MB` | batas RAM guest | |
| `--cpus` | `num-cores=N` | vCPU | |
| `--serial` | `hardware=virtio-console,num=N,name=hvc<N-1>,type=file,path=jalur` | satu kanal `hvc` per flag | `num` 1-based; pemetaan `/dev/hvcN` **diverifikasi di Tugas 6** |
| `--serial` | `hardware=serial,type=file,path=jalur` | log kernel awal | |
| `--socket` | jalur | soket `crosvm_control` | |
| `--gpu` | `backend=gfxstream` \| `backend=2d` | mode grafis | nilai telanjang ditolak |
| `--shared-dir` | jalur | virtio-fs | Linux/Android saja; tidak ada di Windows |
| `--net` | — | **tidak dikirim** | crosvm hanya menerima TAP/host-ip; kebijakan jaringan di supervisor |

Bentuk di atas sudah diukur pada binary Windows dari commit pin; lihat
`docs/reference/crosvm-flags.md`.
```

- [x] **Langkah 5: Cocokkan kode dengan bantuan**

```bash
cd ~/serapis
cargo test -p serapis-hypervisor
SERAPIS_CROSVM_BIN=~/src/crosvm/target/release/crosvm \
  cargo test -p serapis-hypervisor --test cli_conformance -- --ignored
```

Tes kedua menjalankan binary dan memastikan argv diterima parser. Bila ada flag di
`crates/serapis-hypervisor/src/lib.rs` yang tidak ada di bantuan, perbaiki `argv()` **dan**
tesnya. Jangan menambahkan flag yang tidak ada di bantuan.

- [x] **Langkah 6: Commit**

```bash
git add docs/reference/crosvm-flags.md
git commit -m "docs: pin the crosvm flags M0 relies on"
```

---

### Tugas 2 — Baseline Linux dengan Cuttlefish

Tujuannya bukan memakai Cuttlefish, melainkan membuktikan bahwa mesin ini memang bisa
menjalankan Android, dan mendapatkan **argv crosvm yang sudah terbukti** sebagai pembanding.

**Berkas:**
- Buat: `docs/evidence/2026-12-01-m0-linux.md`

- [x] **Langkah 1: Siapkan paket host**

```bash
mkdir -p ~/cf && cd ~/cf
tar xf ~/Downloads/cvd-host_package.tar.gz
unzip -o ~/Downloads/aosp_cf_x86_64_phone-img-*.zip
ls boot.img super.img userdata.img vendor_boot.img
```

- [x] **Langkah 2: Jalankan Cuttlefish**

```bash
cd ~/cf
HOME=$PWD ./bin/launch_cvd --daemon --report_anonymous_usage_stats=n \
  --cpus=4 --memory_mb=3072 --verbosity=debug 2>&1 | tee ~/serapis/run/cf-launch.log
```

- [x] **Langkah 3: Tunggu boot selesai**

```bash
adb devices
adb -s 127.0.0.1:6520 wait-for-device
adb -s 127.0.0.1:6520 shell getprop sys.boot_completed
```

Yang diharapkan: `1` dalam waktu < 90 detik setelah `launch_cvd` selesai.

- [x] **Langkah 4: Simpan argv crosvm pembanding**

```bash
grep -o 'crosvm[^"]*run[^"]*' ~/serapis/run/cf-launch.log | head -1 \
  | tee ~/serapis/run/cf-crosvm-argv.txt
```

Bila baris tidak ditemukan, cari di `~/cf/cuttlefish/instances/*/logs/` dan sebutkan jalur
yang dipakai di berkas bukti. Yang penting: satu baris argv lengkap yang terbukti boot.

- [x] **Langkah 5: Hentikan dan catat**

```bash
cd ~/cf && HOME=$PWD ./bin/stop_cvd
```

Tulis di `docs/evidence/2026-12-01-m0-linux.md`:

```markdown
## Tugas 2 — baseline Cuttlefish

| Butir | Nilai |
|---|---|
| tanggal | 2026-12-01 |
| build ID image | <isi> |
| crosvm commit | <isi dari Tugas 1> |
| CPU / RAM / GPU | <isi> |
| waktu sampai `boot_completed` | <isi> detik |
| berkas argv pembanding | `run/cf-crosvm-argv.txt` |
```

---

### Tugas 3 — Replay argv crosvm secara manual

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-linux.md`

- [x] **Langkah 1: Hasilkan rencana peluncuran**

```bash
cd ~/serapis
cargo run -p serapis-hypervisor --bin serapis-m0 -- \
  plan --backend kvm --root ~/serapis/run/m0 --mem 3072 --profile phone
```

Yang diharapkan: satu baris `crosvm run ...` tercetak, dan `run/m0/plan.json` tertulis.
Bila tercetak `pelanggaran:`, hentikan dan perbaiki `LaunchSpec` lebih dulu.

- [x] **Langkah 2: Jalankan tanpa GPU**

```bash
cd ~/src/crosvm
timeout 180 ./target/release/crosvm \
  run --initrd ~/serapis/run/m0/initramfs.img \
  --block path=~/serapis/run/m0/super.img --params "console=hvc0" \
  --mem size=3072 --cpus num-cores=4 \
  --serial hardware=serial,type=file,path=~/serapis/run/m0/serial.log \
  --serial hardware=virtio-console,num=1,name=hvc0,type=file,path=~/serapis/run/m0/hvc0.log \
  --socket ~/serapis/run/m0/crosvm.sock \
  ~/serapis/run/m0/kernel
```

Jalankan persis argumen yang dicetak `serapis-m0 plan`, bukan salinan di atas — baris di
atas hanya menunjukkan bentuknya. Bila berbeda, `plan.json` yang benar.

Yang diharapkan: `serial.log` bertambah dan berisi pesan kernel. Boot penuh belum syarat
lulus di langkah ini; yang diuji adalah kernel menerima deskripsi perangkat.

- [x] **Langkah 3: Bandingkan dengan argv Cuttlefish**

```bash
diff <(tr ' ' '\n' < ~/serapis/run/cf-crosvm-argv.txt | sort) \
     <(tr ' ' '\n' < ~/serapis/run/m0/argv.txt | sort)
```

Tulis perbedaan yang berarti di berkas bukti: perangkat apa yang dikirim Cuttlefish dan
tidak dikirim rencana kita, dan sebaliknya. Perbedaan ini adalah daftar kerja Tugas 4–6.

- [x] **Langkah 4: Commit**

```bash
git add docs/evidence/2026-12-01-m0-linux.md
git commit -m "docs(m0): record the Linux baseline and argv diff"
```

---

### Tugas 4 — `adb` dari host (terblokir, menunggu keputusan jaringan)

Ini gate yang tidak ada di rencana awal: tanpa `adb` yang bisa dijangkau host, jembatan
developer M1 (ADR-0003) tidak mungkin dibangun. Lebih baik gagal di sini.

**Status: terblokir sejak 2026-12-01.** Rencana lama mengasumsikan `--net slirp`, dan
asumsi itu salah pada pin `80376d9`:

| Temuan | Bukti |
|---|---|
| `--net` hanya menerima `tap-name`, `tap-fd`, atau triplet `host-ip`/`netmask`/`mac` | `run --help`; `src/crosvm/cmdline.rs:1528` |
| `--net` tidak ada di build Windows (`cfg(all(unix, feature = "net"))`) | 0 kemunculan di `run --help` Windows |
| slirp bawaan crosvm **hanya Windows** | `net_util/src/slirp/sys.rs:8` — `compile_error!("Unsupported platform (slirp supported only on Windows)")` |
| di Windows, slirp adalah proses terpisah yang dijalankan broker | subperintah `run-slirp --bootstrap` |

Akibatnya penerusan port `adb` tidak bisa ditulis sebagai satu flag. Pilihannya:

1. **Linux:** TAP + NAT host. Butuh `CAP_NET_ADMIN`/root, bertentangan dengan D5
   (tanpa admin). Hanya layak bila dipasang sebagai helper sekali-jalan saat instalasi.
2. **Linux:** NAT user-mode eksternal (passt atau slirp4netns) yang dihubungkan sebagai
   backend `vhost-user-net`. Perlu bukti bahwa crosvm pada pin ini bisa memakai
   `tap-fd`/backend itu.
3. **Windows:** jalur broker `run-mp` yang menjalankan `run-slirp`; penerusan port harus
   dikonfigurasi di sisi slirp, bukan di CLI `run`.

Keputusan ini tidak boleh diambil dengan menebak. Urutannya: Tugas 2 mencatat bagaimana
Cuttlefish memberi jaringan, lalu tulis ADR baru untuk mekanisme jaringan v1. Sebelum ADR
itu ada, Tugas 4 tetap terblokir dan `LaunchSpec` sengaja tidak mengirim `--net`
(dikunci oleh tes `argv_never_emits_net_because_crosvm_needs_a_tap`).

Berkas yang akan berubah setelah keputusan: `crates/serapis-hypervisor/src/lib.rs`,
`tests/spec.rs`, `src/bin/serapis_m0.rs`, `docs/evidence/2026-12-01-m0-linux.md`.

- [ ] **Langkah 1: Ukur jalur jaringan Cuttlefish** (Tugas 2)
- [ ] **Langkah 2: Tulis ADR mekanisme jaringan v1**
- [ ] **Langkah 3: Implementasi sesuai ADR, dengan tes lebih dulu**
- [ ] **Langkah 4: Buktikan `adb connect` dari host, rekam di berkas bukti**

---

### Tugas 5 — `screencap`

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-linux.md`

- [x] **Langkah 1: Ambil tangkapan layar** *(diukur pada baseline Cuttlefish `0.0.0.0:6520` karena Tugas 4 terblokir)*

```bash
adb -s 127.0.0.1:6520 exec-out screencap -p > ~/serapis/run/m0/shot.png
python3 - <<'PY'
from pathlib import Path
data = Path.home().joinpath("serapis/run/m0/shot.png").read_bytes()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "bukan PNG"
print("ukuran:", len(data), "byte")
PY
```

Yang diharapkan: PNG valid, ukuran > 100 KB untuk layar 1080×2400.

- [x] **Langkah 2: Buktikan SurfaceFlinger hidup** *(diukur pada baseline Cuttlefish `0.0.0.0:6520`)*

```bash
adb -s 127.0.0.1:6520 shell dumpsys SurfaceFlinger --list | head -20
adb -s 127.0.0.1:6520 shell service check SurfaceFlinger
```

Yang diharapkan: `found` dan daftar layer yang tidak kosong.

- [x] **Langkah 3: Catat di berkas bukti**

Tulis ukuran PNG, jumlah layer, dan hasil `service check` di tabel Tugas 5.

- [x] **Langkah 4: Commit**

```bash
git add docs/evidence/2026-12-01-m0-linux.md
git commit -m "docs(m0): record the headless boot and screencap evidence"
```

---

### Tugas 6 — Lima kanal `hvc`

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-linux.md`
- Ubah: `docs/reference/boot-properties.md` bila peta kanal berubah

- [x] **Langkah 1: Lihat perangkat di guest** *(diverifikasi di guest Cuttlefish & langsung di `crosvm 80376d9` + GKI `6.12.74` via initramfs probe)*

```bash
adb -s 127.0.0.1:6520 shell 'ls -l /dev/hvc*'
```

Yang diharapkan: `hvc0`–`hvc4`. Bila hanya `hvc0` yang muncul, lanjut ke Langkah 4.

- [x] **Langkah 2: Buktikan arah guest→host**

```bash
adb -s 127.0.0.1:6520 shell 'echo selftest-hvc3 > /dev/hvc3'
head -c 200 ~/serapis/run/m0/hvc3.log
```

Bentuk `--serial` sudah terukur: `hardware=virtio-console,num=N,type=file,path=...`
menulis ke berkas biasa, jadi tidak perlu `socat`. Yang diuji adalah **string dari
guest muncul di sisi host kanal 3**, bukan cara mediumnya.

- [x] **Langkah 3: Catat hasilnya**

Tulis di berkas bukti: jumlah `/dev/hvc*` yang terlihat dan apakah `selftest-hvc3` muncul di
sisi host. Dua baris itu menentukan apakah ADR-0004 bertahan apa adanya.

- [ ] **Langkah 4: Bila hanya satu kanal terbentuk** *(tidak berlaku — lima kanal terbentuk 1:1)*

Jangan mengubah ADR diam-diam. Tulis temuan dan usulannya di berkas bukti:

```markdown
## Temuan: satu kanal, bukan lima

crosvm 80376d9 hanya membuat /dev/hvc0 dari lima flag --serial virtio-console.
Konsekuensi: peta kanal ADR-0004 gagal. Usulan: satu kanal dengan id aliran 1 byte
(0=log kernel, 1=logcat, 2=RPC, 3=event), dibingkai serapis-agent-protocol.
```

Buka issue berlabel `adr`, lalu lanjutkan M0 — kegagalan ini tidak memblokir Tugas 7–12.

- [x] **Langkah 5: Commit**

```bash
git add docs/evidence/2026-12-01-m0-linux.md docs/reference/
git commit -m "docs(m0): verify the hvc channel map in the guest"
```

---

### Tugas 7 — `crosvm_control` pause/resume

**Berkas:**
- Buat: `tools/m0/crosvm_control_probe.py`
- Ubah: `docs/reference/control-api.md` (transport VMM)

- [x] **Langkah 1: Catat simbol yang benar dari sumber**

```bash
grep -n 'pub extern "C" fn' ~/src/crosvm/crosvm_control/src/lib.rs
```

Salin nama dan tanda tangan fungsi ke `docs/reference/control-api.md`. Jangan menebak nama.

- [x] **Langkah 2: Tulis probe**

Buat `tools/m0/crosvm_control_probe.py`:

```python
"""Memanggil satu simbol crosvm_control lewat ctypes.

Dipakai M0 untuk membuktikan jalur kendali VMM (ADR-0004) tanpa menulis FFI Rust
lebih dulu. Nama simbol selalu diberikan lewat --call, karena nama itulah yang
harus dibaca dari sumber crosvm, bukan ditebak.
"""

from __future__ import annotations

import argparse
import ctypes
import sys


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--lib", required=True, help="libcrosvm_control.so / .dll")
    parser.add_argument("--socket", required=True, help="jalur --socket crosvm")
    parser.add_argument("--call", required=True, help="mis. crosvm_pause_vm")
    parser.add_argument("--restype", default="bool", choices=["bool", "int"])
    args = parser.parse_args()

    lib = ctypes.CDLL(args.lib)
    function = getattr(lib, args.call, None)
    if function is None:
        print(f"simbol {args.call} tidak ada di {args.lib}", file=sys.stderr)
        return 2

    function.argtypes = [ctypes.c_char_p]
    function.restype = ctypes.c_bool if args.restype == "bool" else ctypes.c_int

    result = function(args.socket.encode())
    print(f"{args.call}({args.socket}) -> {result}")
    return 0 if result else 1


if __name__ == "__main__":
    raise SystemExit(main())
```

- [x] **Langkah 3: Uji pause dan resume**

```bash
cd ~/src/crosvm && cargo build --release -p crosvm_control
python3 ~/serapis/tools/m0/crosvm_control_probe.py \
  --lib target/release/libcrosvm_control.so \
  --socket ~/serapis/run/m0/crosvm.sock --call crosvm_pause_vm
python3 ~/serapis/tools/m0/crosvm_control_probe.py \
  --lib target/release/libcrosvm_control.so \
  --socket ~/serapis/run/m0/crosvm.sock --call crosvm_resume_vm
```

Yang diharapkan: `-> True` dua kali, dan `adb shell` menggantung selama pause lalu pulih.
Perilaku menggantung itu **bukti**, bukan bug: vCPU benar-benar berhenti.

- [x] **Langkah 4: Commit**

```bash
git add tools/m0/crosvm_control_probe.py docs/reference/control-api.md
git commit -m "feat(m0): probe the crosvm control ABI from the host"
```

---

### Tugas 8 — gfxstream ke jendela, dan fps

Tugas paling penting di M0. Semua angkanya menjadi pembanding untuk Windows.

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-linux.md`

- [ ] **Langkah 1: Hasilkan rencana dengan GPU host**

```bash
cd ~/serapis
cargo run -p serapis-hypervisor --bin serapis-m0 -- \
  plan --backend kvm --gpu host \
  --root ~/serapis/run/m0-gpu --mem 3072 --profile phone
```

- [ ] **Langkah 2: Jalankan dan lihat jendela**

Jalankan argumen yang dicetak. Yang diharapkan: jendela crosvm menampilkan home screen
Android, bukan kotak hitam.

- [ ] **Langkah 3: Buktikan jendela berisi, bukan hitam**

```bash
sudo apt install -y xdotool imagemagick
WID=$(xdotool search --name crosvm | head -1)
import -window "$WID" ~/serapis/run/m0-gpu/window-1.png
sleep 2
import -window "$WID" ~/serapis/run/m0-gpu/window-2.png
sha256sum ~/serapis/run/m0-gpu/window-*.png
```

Yang diharapkan: dua hash berbeda. Dua gambar identik berarti jendela membeku.

- [ ] **Langkah 4: Ukur fps di guest**

```bash
adb -s 127.0.0.1:6520 shell 'dumpsys SurfaceFlinger --list'
adb -s 127.0.0.1:6520 shell 'dumpsys SurfaceFlinger --latency "<layer>"' \
  > ~/serapis/run/m0-gpu/latency.txt
python3 - <<'PY'
from pathlib import Path
rows = [l.split() for l in Path.home().joinpath("serapis/run/m0-gpu/latency.txt").read_text().splitlines()]
stamps = [int(r[1]) for r in rows if len(r) == 3 and r[1].isdigit() and int(r[1]) > 0]
if len(stamps) < 2:
    raise SystemExit("tidak ada frame terukur")
span = (stamps[-1] - stamps[0]) / 1e9
print(f"{len(stamps)} frame dalam {span:.2f} s = {len(stamps)/span:.1f} fps")
PY
```

Ganti `<layer>` dengan layer aplikasi uji. Aplikasi uji: satu APK GLES sederhana, dipasang
dengan `adb install` sebelum langkah ini.

- [ ] **Langkah 5: Klasifikasikan hasilnya**

```bash
cargo run -p serapis-hypervisor --bin serapis-m0 -- assess \
  --log ~/serapis/run/m0-gpu/crosvm.log --booted --screencap \
  --frames 1 --fps <angka dari langkah 4>
```

Yang diharapkan di KVM: `hipotesis: lulus`. Bila tidak, catat hipotesis yang keluar beserta
baris buktinya — jangan menyimpulkan sendiri.

- [ ] **Langkah 6: Commit**

```bash
git add docs/evidence/2026-12-01-m0-linux.md
git commit -m "docs(m0): measure gfxstream on KVM"
```

---

### Tugas 9 — Build crosvm untuk Windows

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-windows.md`

- [ ] **Langkah 1: Bangun di Developer PowerShell**

```powershell
git clone https://chromium.googlesource.com/crosvm/crosvm $HOME\src\crosvm
cd $HOME\src\crosvm
git submodule update --init --depth 1 third_party/minijail
git rev-parse HEAD
cargo build --release --features whpx
```

> **Bangun dasar lebih dulu.** `gfxstream` menarik `rutabaga_gfx/gfxstream`, yang butuh pustaka
> gfxstream hasil build terpisah; `cargo build --release --features whpx` membuktikan toolchain
> Windows dan menghasilkan binary untuk merekam `run --help`. Tambahkan `gfxstream` hanya setelah
> pustakanya ada ([Tugas 11](2026-12-01-m0-feasibility.md)).

Dua jebakan yang sudah terukur, jangan diulang:

| Gejala | Sebab | Tindakan |
|---|---|---|
| `patch location ...\third_party\minijail\... does not contain packages matching 'minijail'` | submodule belum diinisialisasi | `git submodule update --init --depth 1 third_party/minijail` |
| panic `deps("...\target\debug\build\deps") directory not found` | `prebuilts` menaikkan tiga tingkat dari `OUT_DIR` | buat `target\<profil>\build\deps` sebelum build |

Yang diharapkan: `target\release\crosvm.exe` ada.

- [ ] **Langkah 2: Catat kegagalan pertama, bukan seluruhnya**

Bila build gagal, salin **hanya baris galat pertama** ke berkas bukti, lalu tambahkan
prasyarat yang kurang ke tabel §0.2. Kegagalan build Windows hampir selalu berupa prasyarat
yang hilang, bukan bug kode.

- [ ] **Langkah 3: Verifikasi binary**

```powershell
.\target\release\crosvm.exe version
.\target\release\crosvm.exe run --help | Select-String -Pattern "whpx|gfxstream|block|serial"
```

Yang diharapkan: `crosvm 0.1.0` dan kata kunci muncul di bantuan. `--version` tidak ada;
`--virtio-console` juga tidak ada (kanal memakai `--serial hardware=virtio-console`).

- [ ] **Langkah 4: Commit**

```bash
git add docs/evidence/2026-12-01-m0-windows.md
git commit -m "docs(m0): record the Windows crosvm build"
```

---

### Tugas 10 — Boot headless di WHPX

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-windows.md`

- [ ] **Langkah 1: Hasilkan rencana Windows**

```powershell
cd $HOME\Dokumen\Projects\Serapis
cargo run -p serapis-hypervisor --bin serapis-m0 -- `
  plan --backend whpx --root $HOME\Dokumen\Projects\Serapis\run\m0-whpx --mem 3072 --profile phone
```

- [ ] **Langkah 2: Jalankan crosvm**

```powershell
$argv = Get-Content $HOME\Dokumen\Projects\Serapis\run\m0-whpx\argv.txt
& $HOME\src\crosvm\target\release\crosvm.exe @argv 2>&1 |
  Tee-Object -FilePath $HOME\Dokumen\Projects\Serapis\run\m0-whpx\crosvm.log
```

- [ ] **Langkah 3: Cek boot** (terblokir sampai mekanisme jaringan di Tugas 4 ada)

```powershell
adb connect 127.0.0.1:6520
adb -s 127.0.0.1:6520 shell getprop sys.boot_completed
```

Yang diharapkan: `1` dalam < 90 detik. Selama Tugas 4 terblokir, bukti boot diambil dari
`hvc0.log`/`serial.log`, bukan dari `adb`.

- [ ] **Langkah 4: Bila gagal, mulai jam 5 hari**

Catat waktu mulai di berkas bukti. Dalam 5 hari kerja, WHPX harus melewati
`boot_completed`. Bila lewat, backend Windows pindah ke QEMU (dokumen desain §2) dan
keputusan itu ditulis di `docs/evidence/2026-12-01-m0-decision.md`, bukan di komentar kode.

- [ ] **Langkah 5: Commit**

```bash
git add docs/evidence/2026-12-01-m0-windows.md
git commit -m "docs(m0): boot Android on WHPX"
```

---

### Tugas 11 — gfxstream di WHPX

**Berkas:**
- Ubah: `docs/evidence/2026-12-01-m0-windows.md`
- Ubah: `docs/evidence/2026-12-01-m0-decision.md` bila gate diputuskan

- [ ] **Langkah 1: Jalankan dengan GPU host**

```powershell
cargo run -p serapis-hypervisor --bin serapis-m0 -- `
  plan --backend whpx --gpu host --root $HOME\Dokumen\Projects\Serapis\run\m0-whpx-gpu --mem 3072
```

Jalankan argumen yang dihasilkan, dan simpan seluruh keluaran ke `crosvm.log`.

- [ ] **Langkah 2: Tentukan nilai bukti, jangan menebak** (butuh jalur `adb` dari Tugas 4 untuk cek `sys.boot_completed` / `screencap` / `dumpsys`; selama Tugas 4 terblokir, boot & keluaran grafis dilihat dari `hvc0.log`/`serial.log` dan jendela host)

Isi tabel ini di berkas bukti sebelum menilai:

| Pertanyaan | Cara tahu |
|---|---|
| Guest boot? | `adb shell getprop sys.boot_completed` = `1` |
| Layar guest berisi? | `adb exec-out screencap -p` lalu ukuran > 100 KB |
| Jendela host menerima frame? | jendela terlihat berubah dalam 10 detik pengamatan; bila hitam, `--frames 0` |
| fps? | `dumpsys SurfaceFlinger --latency` seperti Tugas 8 |

- [ ] **Langkah 3: Klasifikasikan**

```powershell
cargo run -p serapis-hypervisor --bin serapis-m0 -- assess `
  --log $HOME\Dokumen\Projects\Serapis\run\m0-whpx-gpu\crosvm.log `
  --booted --screencap --frames <0 atau 1> --fps <angka>
```

Yang diharapkan: `hipotesis:` berisi **A**, **B**, **C**, atau **D** — bukan tebakan. Baris
`bukti:` yang dicetak disalin apa adanya ke berkas bukti.

- [ ] **Langkah 4: Terapkan kriteria mati**

| Hasil | Tindakan |
|---|---|
| `lulus` | Windows tetap target v1; lanjut Tugas 12 |
| `C-present` atau `D-performa` | Guest sudah benar; perbaiki jalur present atau turunkan target fps, catat sebagai risiko |
| `A-konteks` atau `B-memori-bersama` | Jalankan jam 5 hari untuk gfxstream; bila habis, v1 Linux-only dan Windows jadi v1.5 |

- [ ] **Langkah 5: Commit**

```bash
git add docs/evidence/2026-12-01-m0-windows.md
git commit -m "docs(m0): classify the WHPX gfxstream result"
```

---

### Tugas 12 — Latensi input→frame

Yang diukur di sini adalah **sisi guest**: waktu event input diterima kernel sampai frame
berikutnya dipresentasikan SurfaceFlinger. Round-trip host (RPC `sendTouch` → guest) belum
bisa diukur karena jalur RPC baru ada di M1; menuliskan angka gabungan sekarang berarti
menebak. Batasan itu dicatat, bukan disembunyikan.

**Berkas:**
- Buat: `tools/m0/latency.py`
- Ubah: `docs/evidence/2026-12-01-m0-linux.md`
- Ubah: `docs/evidence/2026-12-01-m0-windows.md`

- [ ] **Langkah 1: Tulis pengolah**

Buat `tools/m0/latency.py`:

```python
"""Menghitung latensi input->frame dari dua keluaran Android.

getevent -lt mencetak stempel waktu kernel dalam detik sejak boot.
SurfaceFlinger --latency mencetak stempel waktu present dalam nanodetik sejak boot.
Keduanya memakai jam monotonic yang sama, jadi selisihnya bermakna.

Batas: hanya sisi guest. Latensi host (jendela, compositor OS) tidak termasuk.
"""

from __future__ import annotations

import argparse
import re
from pathlib import Path

# [   12345.678901] /dev/input/event2: EV_KEY  BTN_TOUCH  DOWN
EVENT_RE = re.compile(r"^\[\s*(\d+)\.(\d+)\].*EV_KEY\s+BTN_TOUCH\s+DOWN")
# Baris latensi: tiga bilangan; kolom kedua adalah waktu present.
FRAME_RE = re.compile(r"^\s*(\d+)\s+(\d+)\s+(\d+)\s*$")


def press_times_ns(path: Path) -> list[int]:
    stamps = []
    for line in path.read_text(errors="replace").splitlines():
        match = EVENT_RE.match(line)
        if match:
            seconds, fraction = match.groups()
            stamps.append(int(seconds) * 10**9 + int(fraction.ljust(9, "0")[:9]))
    return stamps


def frame_times_ns(path: Path) -> list[int]:
    stamps = []
    for line in path.read_text(errors="replace").splitlines():
        match = FRAME_RE.match(line)
        if match:
            present = int(match.group(2))
            if present > 0:
                stamps.append(present)
    return sorted(stamps)


def percentile(values: list[int], fraction: float) -> int:
    index = min(len(values) - 1, int(round(fraction * (len(values) - 1))))
    return values[index]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--events", type=Path, required=True)
    parser.add_argument("--frames", type=Path, required=True)
    args = parser.parse_args()

    presses = press_times_ns(args.events)
    frames = frame_times_ns(args.frames)
    if not presses or not frames:
        print("data kosong: butuh minimal satu tap dan satu frame")
        return 1

    deltas = []
    for press in presses:
        later = [frame for frame in frames if frame >= press]
        if later:
            deltas.append((later[0] - press) // 10**6)

    if not deltas:
        print("tidak ada frame setelah tap: pastikan tap terjadi saat layar aktif")
        return 1

    deltas.sort()
    print(f"n={len(deltas)} p50={percentile(deltas, 0.50)} ms "
          f"p95={percentile(deltas, 0.95)} ms max={deltas[-1]} ms")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
```

- [ ] **Langkah 2: Kumpulkan data di Linux**

```bash
adb -s 127.0.0.1:6520 shell 'getevent -lt' > ~/serapis/run/m0/events.txt &
adb -s 127.0.0.1:6520 shell \
  'for i in $(seq 1 100); do input tap 540 1200; sleep 0.5; done'
adb -s 127.0.0.1:6520 shell 'dumpsys SurfaceFlinger --latency "<layer>"' > ~/serapis/run/m0/frames.txt
kill %1
python3 tools/m0/latency.py --events ~/serapis/run/m0/events.txt --frames ~/serapis/run/m0/frames.txt
```

- [ ] **Langkah 3: Ulangi di Windows dengan berkas yang sama**

Jalankan perintah adb yang sama dari PowerShell; hasilnya diproses skrip yang sama.

- [ ] **Langkah 4: Catat, termasuk batasannya**

Tulis di kedua berkas bukti: p50, p95, max, dan satu kalimat: "diukur di sisi guest; latensi
host belum termasuk dan diukur di M1". Angka 25–60 ms dari riset tetap berstatus hipotesis
sampai baris ini terisi. Gate M0 memakai ambang **p95 ≤ 100 ms di KVM** (tabel putusan
Tugas 13); bila hasilnya di atas ambang, tulis apa adanya dan biarkan gate yang memutuskan.

- [ ] **Langkah 5: Commit**

```bash
git add tools/m0/latency.py docs/evidence/
git commit -m "feat(m0): measure guest-side input latency"
```

---

### Tugas 13 — Putusan gate

**Berkas:**
- Buat: `docs/evidence/2026-12-01-m0-decision.md`
- Ubah: `docs/design/2026-12-01-serapis-design.md` (status dan §2)
- Ubah: `docs/plans/README.md` (status M0)

- [ ] **Langkah 1: Isi tabel putusan**

```markdown
# Putusan M0

| Gate | Syarat | Hasil Linux | Hasil Windows | Putusan |
|---|---|---|---|---|
| Boot Android | `boot_completed` < 90 s | | | |
| Kanal `hvc` | 5 perangkat terpisah | | | |
| Kendali VMM | pause/resume dijawab | | | |
| gfxstream | jendela berisi, fps ≥ 15 | | | |
| Latensi guest | p95 ≤ 100 ms di KVM (sisi guest) | | | |
| Windows v1 | boot + gfxstream dalam 5 hari kerja | — | | |
```

- [ ] **Langkah 2: Tulis konsekuensinya dalam kalimat**

Setiap baris "gagal" harus punya satu kalimat yang menyebut apa yang berubah di dokumen
desain. Contoh bentuk: "Windows tidak lulus gfxstream → v1 Linux-only; §1 dan §2 diubah;
ADR baru ditulis."

- [ ] **Langkah 3: Perbarui dokumen desain**

Ubah baris **Status** menjadi v0.7 dengan kalimat yang menyebut hasil M0. Jangan mengubah
angka gate di §2 setelah pengukuran; bila angka berubah, tulis alasannya di berkas putusan.

- [ ] **Langkah 4: Perbarui indeks rencana**

Ubah status M0 di `docs/plans/README.md` menjadi **Selesai** atau **Gagal — <ringkas>**, dan
ubah status M1 menjadi **Rinci, boleh dimulai** bila gate lulus.

- [ ] **Langkah 5: Jalankan pemeriksaan dan commit**

```bash
cargo xtask ci
git add docs/
git commit -m "docs(m0): record the feasibility verdict"
```

---

## 4. Riwayat revisi rencana

| Tanggal | Perubahan | Alasan |
|---|---|---|
| 2026-12-01 | Versi awal | ditulis bersama scaffold workspace |
| 2026-12-01 | §0 mendapat berkas bukti sendiri; jalur `run/` di Windows dibetulkan ke dalam repo | §0 tidak punya keluaran sehingga pemeriksaan prasyarat tidak bisa ditinjau; `$HOME\serapis` tidak menunjuk ke repositori |
| 2026-12-01 | Ditambah pemeriksa host Linux dan panduan bootstrap | §0 menyebut syarat tanpa cara memeriksanya, dan host Linux belum ada |
| 2026-12-01 | Tugas 1 memakai hasil `run --help` Windows; Tugas 4 ditandai terblokir; ejaan flag di §3 Langkah 2 dibetulkan | `--kernel`, `--disk`, `--virtio-console`, `--net slirp`, dan `--gpu gfxstream` tidak ada/ditolak; slirp bawaan crosvm hanya Windows |
| 2026-12-01 | `--adb-port` dihapus dari Tugas 8/11; syarat LLVM Windows ditandai opsional untuk binary dasar; catatan ketergantungan Tugas 4 | `--adb-port` tidak diimplementasikan selama Tugas 4 terblokir; `crosvm.exe` sudah terbuild tanpa LLVM |
| 2026-12-01 | Sumber artefak §0.3 diperbarui ke branch `aosp-android-latest-release` (`aosp_cf_x86_64_only_phone-userdebug`); catatan `--memory_mb=2048` / `--mem 2048` untuk VM 4 GB | `ci.android.com` mengembalikan `targets: null` pada `aosp-main` per 2026-12-01; VM `serapis-m0-linux` memiliki 3,8 GiB RAM |

Rencana ini berubah hanya dengan alasan yang ditulis di tabel di atas. Perubahan gate
memerlukan ADR, bukan revisi tabel.
