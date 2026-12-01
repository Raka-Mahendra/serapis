# API kontrol

API ini adalah batas antara Shell, VM Supervisor, dan Guest Agent. Ia harus stabil sebelum
kode ditulis, karena setiap perubahan setelahnya memaksa perubahan di tiga proses sekaligus.

Kosakata metode diambil dari `android.emulation.control.EmulatorController` pada Android
Emulator, yang sudah terbukti cukup untuk mengotomasi perangkat Android dari host. Nama
dipertahankan sedekat mungkin agar pengguna yang pernah memakai emulator tidak perlu
mempelajari ulang.

## 1. Transport dan otorisasi

| Aspek | Keputusan |
|---|---|
| Transport | gRPC/HTTP2 di atas kanal `hvc3` (host ↔ guest), `crosvm_control` (host ↔ VMM) |
| Bind | hanya loopback; tidak ada mode yang mendengarkan di antarmuka jaringan |
| Otorisasi | token acak per sesi, dikirim host saat handshake; ditolak setelah 1 kegagalan |
| Versi | `major.minor`; penambahan metode = minor, perubahan semantik = major |
| Batas | setiap panggilan punya tenggat; default 5 detik, `launch` 30 detik, `install` tanpa batas dengan progres |

Aturan yang tidak bisa dinegosiasikan: **tidak ada panggilan tanpa tenggat**. VM yang hang
tidak boleh membuat UI host ikut menggantung.

## 2. Metode

### Status dan siklus hidup

| Metode | Masukan | Keluaran |
|---|---|---|
| `getStatus` | — | `boot_state`, `uptime_ms`, `gpu_mode`, `profile`, `agent_version` |
| `getProperties` | daftar kunci | peta nilai `androidboot.serapis_*` yang aktif |
| `shutdown` | `force: bool` | `ok` |
| `reboot` | — | `ok` |

### Aplikasi

| Metode | Masukan | Keluaran |
|---|---|---|
| `listPackages` | `include_system: bool` | daftar `package_name`, `label`, `version_name`, `icon_png` |
| `installPackage` | stream `apk`, `replace: bool` | `package_name`, `success`, `failure_reason` |
| `uninstallPackage` | `package_name` | `ok` |
| `launchApp` | `package_name`, `activity?` | `task_id`, `surface_id` |
| `stopApp` | `package_name` | `ok` |
| `listTasks` | — | daftar `task_id`, `package_name`, `surface_id`, `state` |
| `resizeTask` | `task_id`, `width`, `height`, `dpi` | `surface_id` |

### Tampilan

| Metode | Masukan | Keluaran |
|---|---|---|
| `getScreenshot` | `task_id?` | PNG |
| `setDisplayPower` | `on: bool` | `ok` |
| `setRotation` | `rotation: 0\|90\|180\|270` | `ok` |
| `setDisplayMode` | `width`, `height`, `dpi`, `refresh` | `ok` |

`getScreenshot` wajib ada sejak M1: ia satu-satunya cara memverifikasi hasil di CI tanpa
mata manusia.

### Input

| Metode | Masukan | Keluaran |
|---|---|---|
| `sendTouch` | `action`, `pointer_id`, `x`, `y`, `pressure` | `ok` |
| `sendScroll` | `x`, `y`, `hscroll`, `vscroll` | `ok` |
| `sendKey` | `keycode`, `meta_state`, `action` | `ok` |
| `sendText` | `text` | `ok` |

Struktur `sendTouch` mengikuti `control_msg.h` scrcpy: `action`, `action_button`, `buttons`,
`pointer_id`, `position`, `pressure`. Itu cukup untuk multi-touch penuh dengan pointer id
terpisah per jari.

### Clipboard dan berkas

| Metode | Masukan | Keluaran |
|---|---|---|
| `getClipboard` | — | `text` atau `uri` |
| `setClipboard` | `text` atau `uri` | `ok` |
| `setClipboardSync` | `enabled: bool` | `ok` |
| `openFile` | `uri` (dari guest) | `granted_path` atau `denied` |
| `shareFolder` | `host_path`, `mode: ro\|rw` | `tag` |

`setClipboardSync` ada karena sinkronisasi otomatis dua arah bukan keinginan semua orang;
scrcpy menyediakan `--no-clipboard-autosync` untuk alasan yang sama.

### Diagnostik

| Metode | Masukan | Keluaran |
|---|---|---|
| `streamLogcat` | `filter?`, `min_level?` | stream baris |
| `streamAudio` | `format: pcm` | stream PCM |
| `getDiagnostics` | — | versi komponen, hash image, profil, log terakhir |

## 3. Padanan CLI

Setiap metode harus punya padanan perintah, dan sebaliknya. Tanpa aturan ini, API dan CLI
akan menyimpang dan hanya satu yang diuji.

| CLI | RPC |
|---|---|
| `serapis status` | `getStatus` |
| `serapis app list` | `listPackages` |
| `serapis app install <apk>` | `installPackage` |
| `serapis app launch <pkg>` | `launchApp` |
| `serapis app shot <pkg> -o out.png` | `getScreenshot` |
| `serapis log` | `streamLogcat` |
| `serapis prop` | `getProperties` |

## 4. Yang sengaja tidak ada

| Tidak ada | Sebab |
|---|---|
| `setGps`, `sendFingerprint`, `setBattery`, `setPosture` | milik emulator; tidak relevan untuk menjalankan APK di desktop |
| Protokol teks gaya Telnet | tidak terenkripsi, tidak punya skema, dan sudah usang |
| Metode yang membuka adb ke jaringan | bertentangan dengan `serapis_adb` |
| `exec` bebas di guest | menambah permukaan serangan tanpa kebutuhan produk |

## 5. Sumber

- Android Emulator, `EmulatorController` dan pemetaan konsol ke gRPC —
  <https://developer.android.com/studio/run/emulator-console>
- scrcpy, `app/src/control_msg.h` —
  <https://github.com/Genymobile/scrcpy/blob/master/app/src/control_msg.h>
- scrcpy, `doc/control.md` —
  <https://github.com/Genymobile/scrcpy/blob/master/doc/control.md>
