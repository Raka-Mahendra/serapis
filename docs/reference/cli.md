# Antarmuka baris perintah

Permukaan CLI ditetapkan lebih awal karena ia adalah kontrak dengan dua audiens sekaligus:
pengguna yang mengetik, dan skrip CI yang memanggilnya. Struktur subperintah mengikuti
Waydroid, yang memisahkan siklus hidup Android (`container`) dari siklus hidup tampilan
(`session`) — pemisahan itu penting untuk Serapis karena keduanya bisa gagal secara
terpisah.

## 1. Bentuk perintah

```
serapis <grup> <perintah> [opsi]
```

| Grup | Perintah | Arti |
|---|---|---|
| `init` | `init` | siapkan direktori, unduh atau verifikasi image, tulis konfigurasi |
| `status` | `status` | keadaan sesi: mati, boot, siap, doze, gagal |
| `session` | `start`, `stop` | siklus hidup VM dan jendela |
| `container` | `start`, `stop`, `restart` | siklus hidup Android di dalam VM, tanpa menyentuh jendela |
| `app` | `list`, `install`, `uninstall`, `launch`, `stop`, `shot` | operasi aplikasi |
| `log` | `log` | alirkan `logcat` atau log supervisor |
| `prop` | `prop` | baca properti `androidboot.serapis_*` yang aktif |
| `image` | `list`, `verify`, `prune` | kelola image lokal |

## 2. Perintah yang ditandai developer

Perintah berikut ada karena audiens pertama adalah developer (ADR-0003). Semuanya harus
selesai di M1, bukan M3.

| Perintah | Arti |
|---|---|
| `serapis app install <apk> --reinstall` | pasang ulang tanpa reboot guest |
| `serapis app shot <pkg> -o file.png` | tangkap layar aplikasi tertentu |
| `serapis app launch <pkg> --wait-ready` | jalankan dan tunggu sampai frame pertama |
| `serapis log --follow --level warn` | alirkan log tanpa membuka UI |
| `serapis status --json` | keluaran mesin, untuk skrip |
| `serapis dev adb` | cetak alamat `adb connect` yang aktif |

`--json` pada setiap perintah yang punya keluaran terstruktur adalah syarat, bukan
tambahan. CI tidak boleh diminta mem-parse teks yang ditujukan untuk manusia.

## 3. Opsi global

| Opsi | Default | Arti |
|---|---|---|
| `--profile <nama>` | `phone` | profil perangkat dari `profiles/` |
| `--data-dir <path>` | per-OS, lihat bawah | lokasi image dan keadaan |
| `--log-level <level>` | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| `--no-window` | mati | jalankan tanpa jendela, untuk tes |
| `--gpu <mode>` | `host` | `host`, `guest`, `none` |

Lokasi data default mengikuti konvensi masing-masing OS, bukan satu folder tersembunyi di
root proyek:

| OS | Lokasi |
|---|---|
| Linux | `$XDG_DATA_HOME/serapis` atau `~/.local/share/serapis` |
| Windows | `%LOCALAPPDATA%\Serapis` |

## 4. Idempotensi

`serapis init` harus aman dijalankan berulang kali. Menjalankan `init` pada instalasi yang
sudah benar tidak boleh mengunduh ulang image, tidak boleh menimpa data pengguna, dan
harus keluar dengan kode `0`.

`serapis init --force` adalah satu-satunya cara menghapus dan menyiapkan ulang, dan ia wajib
meminta konfirmasi kecuali `--yes` diberikan.

## 5. Kode keluar

| Kode | Arti |
|---|---|
| `0` | berhasil |
| `1` | kesalahan umum |
| `2` | pemakaian salah (argumen tidak valid) |
| `3` | prasyarat tidak terpenuhi (virtualisasi mati, image tidak ada) |
| `4` | guest gagal boot |
| `5` | operasi ditolak karena mode tidak kompatibel (mis. snapshot pada mode grafis host) |

Kode `5` ada khusus agar skrip bisa membedakan "tidak bisa" dari "gagal".

## 6. Sumber

- Waydroid, `tools/helpers/arguments.py` — struktur subperintah `init`, `status`, `session`,
  `container`, `app`, `prop` —
  <https://github.com/waydroid/waydroid/blob/main/tools/helpers/arguments.py>
- Android Emulator, pola port loopback eksplisit (`-grpc localhost:8556`) —
  <https://developer.android.com/studio/run/emulator-commandline>
