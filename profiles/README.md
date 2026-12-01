# Profil perangkat

Satu berkas JSON = satu bentuk perangkat. Profil menggantikan kode khusus per faktor bentuk,
sehingga menambah "TV" atau "lipat" tidak menyentuh kode supervisor.

Pola ini diambil dari Cuttlefish, yang menyimpan `config_phone.json`, `config_tablet.json`,
`config_tv.json`, dan `config_wear.json` dengan struktur yang sama dan hanya berbeda nilai.

## Skema

| Kunci | Tipe | Wajib | Arti |
|---|---|---|---|
| `name` | string | ya | harus sama dengan nama berkas tanpa `.json` |
| `description` | string | tidak | satu kalimat, untuk manusia |
| `display.width` | int | ya | lebar logis dalam piksel |
| `display.height` | int | ya | tinggi logis dalam piksel |
| `display.dpi` | int | ya | kerapatan logis |
| `display.refresh` | int | ya | refresh rate yang dilaporkan ke SurfaceFlinger |
| `resources.vcpus` | int | ya | jumlah vCPU guest |
| `resources.memory_mb` | int | ya | RAM guest, dalam MB |
| `gpu_mode` | enum | ya | `host`, `guest`, atau `none` |
| `snapshot_ok` | bool | ya | apakah profil ini mengizinkan snapshot |

## Aturan

1. **`name` harus cocok dengan nama berkas.** Profil `tablet` hanya boleh berada di
   `profiles/tablet.json`.
2. **`snapshot_ok: true` hanya sah bila `gpu_mode` bernilai `guest`.** Kombinasi grafis
   akselerasi dan snapshot ditolak oleh crosvm dan Cuttlefish
   ([ADR-0005](../docs/adr/0005-snapshot-as-separate-mode.md)). Profil `snapshot.json`
   adalah satu-satunya yang memenuhinya.
3. **Profil tidak boleh menyimpan jalur host.** Tidak ada kunci untuk folder bersama, port,
   atau lokasi image; semuanya datang dari opsi CLI. Profil yang memuat jalur akan rusak
   begitu dipindahkan ke mesin lain.
4. **Nilai adalah kontrak.** Mengubah `phone.json` mengubah tampilan semua pengguna yang
   memakai profil default, jadi perubahan nilai dianggap perubahan perilaku dan dicatat di
   CHANGELOG.

## Pemetaan ke properti boot

Setiap kunci diteruskan ke guest sebagai properti `androidboot.serapis_*`:

| Profil | Properti |
|---|---|
| `display.width` | `serapis_width` |
| `display.height` | `serapis_height` |
| `display.dpi` | `serapis_dpi` |
| `display.refresh` | `serapis_refresh` |
| `gpu_mode` | `serapis_gpu_mode` |
| `name` | `serapis_profile` |
| `snapshot_ok` | `serapis_snapshot_ok` |

`resources.vcpus` dan `resources.memory_mb` tidak diteruskan ke guest sebagai properti; ia
dipakai supervisor saat menyusun argumen crosvm.

Rincian kontrak properti ada di [boot-properties](../docs/reference/boot-properties.md).
