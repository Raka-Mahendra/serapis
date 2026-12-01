# 0008 — Mekanisme jaringan user-mode v1 dan jembatan developer

- **Tanggal:** 2026-12-01
- **Status:** **Diusulkan** — menunggu tinjauan sebelum mengubah `LaunchSpec` (Tugas 4 M0)
- **Memperjelas:** keputusan D5 pada [dokumen desain §0](../design/2026-12-01-serapis-design.md) dan Tugas 4 pada [rencana M0](../plans/2026-12-01-m0-feasibility.md)
- **Terkait:** [ADR-0003](0003-developer-first.md), [ADR-0004](0004-hvc-control-channel.md), [referensi flag crosvm](../reference/crosvm-flags.md)

## Konteks

Keputusan D5 mewajibkan jaringan *user-mode NAT (slirp)* tanpa hak admin/UAC dan tanpa driver TAP sistem, sementara [ADR-0003](0003-developer-first.md) dan Tugas 4 M0 mewajibkan jembatan `adb` dari host ke guest.

Pada binary `crosvm` pin `80376d9fc557e3d6a43de84f43a93e49e535d5dd`, asumsi awal `--net slirp` tidak ada di kedua OS. Fakta yang diverifikasi langsung dari kode sumber, bantuan CLI, dan uji coba di `serapis-m0-linux`:

| Platform / sumber | Temuan terukur | Sumber / bukti |
|---|---|---|
| `--net` di `crosvm` | `#[cfg(all(unix, feature = "net"))]`; hanya menerima `tap-name=...`, `tap-fd=...`, atau `host-ip=...,netmask=...,mac=...` | `src/crosvm/cmdline.rs:1483-1528`, `crosvm run --help` |
| `slirp` di luar Windows | Ditolak saat kompilasi: `compile_error!("Unsupported platform (slirp supported only on Windows)")` | `net_util/src/slirp/sys.rs:8-10` |
| `--vhost-user` di Linux | Tersedia (`type=net,socket=...`), tetapi paket `passt` Ubuntu 24.04 (`0.0~git20240220.1e6f92b-1`) **tidak** memiliki `--vhost-user` | `crosvm run --help` baris 771–778; `passt --help` |
| `unshare -Urn` + `slirp4netns` + `--net tap-fd` di Linux | User biasa tanpa root membuka `tap0` + `br0` + `slirp4netns --api-socket=...`; `add_hostfwd` (`127.0.0.1:16520` → `10.0.2.15:5555`) melayani TCP `serapis-tapfd-ok` dan `ping 10.0.2.2` `0%` loss (`1,046 ms`) | Uji langsung pada `crosvm 80376d9` + GKI `6.12.74` di `serapis-vm` |
| Windows `run-mp` + `run-slirp` | `crosvm run-mp` meluncurkan proses anak `run-slirp` dan `device net` (`10.0.2.0/24`, DNS `10.0.2.3`, DHCP `10.0.2.4`) secara otomatis tanpa admin | `src/crosvm/sys/windows/broker.rs:639-650, 1437-1539`, `net_util/src/slirp/sys/windows/handler.rs:697-736` |
| Batas `run-slirp` Windows | `SlirpStartupConfig` tidak memuat konfigurasi `hostfwd`, dan `create_slirp_context` tidak memanggil `add_hostfwd` | `net_util/src/slirp/sys/windows.rs:342-347`, `handler.rs:631-739` |
| Cuttlefish (Tugas 2) | Memakai 2× `--net=tap-name=cvd-{m,e}tap-01` milik grup `cvdnetwork` plus `--vsock=cid=3` + `socket_vsock_proxy` (`6520` ↔ `5555`) | [bukti M0 Linux](../evidence/2026-12-01-m0-linux.md) |

## Keputusan yang diusulkan

Memisahkan dua fungsi jaringan — **NAT keluar guest** dan **jembatan developer (`adb`)** — dengan mekanisme per OS yang memanfaatkan kemampuan bawaan tanpa hak admin:

| Kebutuhan | Linux (KVM) | Windows (WHPX) | Catatan |
|---|---|---|---|
| NAT keluar guest (internet/LAN) | Supervisor membuat namespace `unshare -Urn` (`tap0` + `br0`), menjalankan `slirp4netns --configure --api-socket=...`, lalu mewariskan FD ke `crosvm run --net tap-fd=<fd>` | Supervisor menjalankan `crosvm run-mp` agar broker internal menyalakan `run-slirp` + `device net` (`10.0.2.0/24`) | Kedua jalur tidak memerlukan hak root/UAC atau driver TAP sistem |
| Jembatan developer (`adb` host→guest) | `slirp4netns` API `add_hostfwd` pada `127.0.0.1:<port>` → `10.0.2.15:5555` | M1: terowongan TCP loopback di atas kanal `hvc3` / `Guest Agent` ([ADR-0004](0004-hvc-control-channel.md)), **atau** (bila diperlukan di M0 sebelum `Guest Agent` ada) patch kecil pada `SlirpStartupConfig` untuk memanggil `slirp_add_hostfwd` | `adb` hanya diikat ke `127.0.0.1`, bukan `0.0.0.0` |
| Prasyarat host | `kernel.apparmor_restrict_unprivileged_userns=0` pada Ubuntu 24.04+ (sama seperti Cuttlefish) | `crosvm.exe` dibangun dengan fitur default (`net` + `slirp`) dan `libslirp-0.dll` tersedia di samping biner | — |

Aturan pelengkap:

1. **Tidak ada listener di antarmuka jaringan eksternal.** Baik `add_hostfwd` (`slirp4netns`) maupun proksi `adb` selalu terikat ke `127.0.0.1`.
2. **Validasi prasyarat userns di Linux.** Bila user namespace tidak diizinkan oleh kernel/AppArmor, supervisor gagal cepat dengan pesan diagnostik yang jelas daripada jatuh ke mode tanpa jaringan secara diam-diam.
3. **Kontrak `LaunchSpec` menunggu persetujuan ADR ini.** Selama status masih *Diusulkan*, `LaunchSpec::argv()` tetap tidak memancarkan `--net`.

## Alternatif yang ditolak

| Alternatif | Alasan ditolak |
|---|---|
| **Backend `vhost-user-net` eksternal** (`--vhost-user type=net,socket=...` atau `passt --vhost-user`) | Paket `passt` Ubuntu 24.04 tidak menyediakan `--vhost-user`; membangun atau membundel daemon `vhost-user-net` sendiri menggandakan kerumitan protokol virtio-net + stack TCP/IP di kedua OS padahal `slirp4netns --api-socket` + `--net tap-fd` (Linux) dan `run-slirp` (Windows) sudah ada |
| **Perangkat TAP persisten + NAT di host** (`ip tuntap` host / `cuttlefish-base` / driver TAP Windows) | Memerlukan root/`CAP_NET_ADMIN` atau installer berhak administrator (UAC), melanggar keputusan D5 |
| **`vsock` + `socket_vsock_proxy`** (pola Cuttlefish) | Melanggar [ADR-0004](0004-hvc-control-channel.md) karena `/dev/vhost-vsock` tidak tersedia di Windows |

## Konsekuensi

- **Sebelum disetujui:** `crates/serapis-hypervisor/src/lib.rs` dan tes `argv_never_emits_net_because_crosvm_needs_a_tap` tidak diubah.
- **Setelah disetujui:**
  - `LaunchSpec` di Linux menerima descriptor `tap-fd` dari supervisor ketika `NetMode::Slirp` aktif dan memancarkan `--net tap-fd=<fd>`.
  - `LaunchSpec` di Windows menggunakan subperintah `run-mp` untuk profil non-headless yang membutuhkan jaringan (`slirp`).
  - Tugas 4 M0 dapat dilanjutkan untuk menguji `adb connect 127.0.0.1:<port>` ke guest AOSP penuh pada `serapis-vm`, sekaligus menentukan apakah `Windows` pada M0 memakai `hvc0` + jendela untuk verifikasi awal atau menambah dukungan `hostfwd` di `run-slirp`.

## Pertanyaan untuk peninjau

Poin-poin ini menentukan isi `LaunchSpec`, jadi keputusannya diambil sebelum kode ditulis.

| # | Pertanyaan | Pilihan | Rekomendasi |
|---|---|---|---|
| Q1 | Apakah jalur Linux `unshare -Urn` + `slirp4netns` + `--net tap-fd` disetujui? | (a) ya; (b) tidak, cari jalur lain | **(a)** — satu-satunya jalur yang terbukti bekerja tanpa root pada binary pin |
| Q2 | Untuk `adb` di Windows pada M0, pakai terowongan `hvc3`/`Guest Agent` atau patch `hostfwd` di `run-slirp`? | (a) `hvc3` (konsisten ADR-0004, tidak mengubah crosvm); (b) patch `run-slirp` (lebih cepat dipakai, membawa patch pin) | **(a)** — menghindari fork crosvm, dan `adb` tetap satu jalur di kedua OS |
| Q3 | Bila userns diblokir AppArmor, supervisor gagal cepat atau jatuh ke mode tanpa jaringan? | (a) gagal cepat dengan diagnostik; (b) fallback diam-diam | **(a)** — butir 2 aturan pelengkap; jaringan yang hilang tanpa pesan menghasilkan bug yang sulit dilacak |
| Q4 | Apakah `net_util` `slirp` di Windows boleh dianggap prasyarat rilis (`libslirp-0.dll` dibundel)? | (a) ya, dibundel; (b) tanpa slirp di Windows v1 | **(a)** — NAT keluar wajib untuk v1, dan `run-slirp` sudah membutuhkannya |
| Q5 | Apakah Tugas 4 (kode `LaunchSpec`) boleh dimulai segera setelah Q1–Q4 dijawab? | (a) ya; (b) tunggu setelah Tugas 8 lulus | **(a)** — ADR ini dan Tugas 8 tidak saling bergantung; Tugas 8 terhalang oleh boot guest, bukan oleh jaringan |

Sampai Q1–Q5 dijawab, `LaunchSpec::argv()` tetap tidak memancarkan `--net`, dan tes
`argv_never_emits_net_because_crosvm_needs_a_tap` tetap dipertahankan sebagai pengunci.

