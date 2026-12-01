# 0004 — Kanal kontrol host–guest memakai virtio-console, bukan vsock

- **Tanggal:** 2026-12-01
- **Status:** Diterima
- **Menggantikan:** asumsi vsock pada dokumen desain §1, §3, dan §6

## Konteks

Desain awal memakai satu jalur untuk dua hal yang berbeda: RPC host↔guest (launch app,
clipboard, logcat) dan kendali host↔VMM (pause, snapshot, balloon), keduanya lewat vsock.

Dua bukti membatalkan asumsi itu.

Pertama, dokumentasi crosvm menyatakan bahwa crosvm "assumes that the host has a vsock device
at `/dev/vhost-vsock`". Jalur itu ada di Linux. Tidak ada padanannya yang terdokumentasi
untuk host Windows, dan backend WHPX sendiri ditandai "Tested upstream: no" pada halaman
hypervisor crosvm. Membangun protokol kontrol di atas perangkat yang mungkin tidak ada di
salah satu dari dua target platform adalah risiko yang tidak perlu.

Kedua, crosvm sudah menyediakan `crosvm_control`, pustaka dengan header C yang dihasilkan
saat build, sebagai "programmatic way to interface with crosvm as a substitute to the CLI".
Artinya kendali VMM tidak perlu kita karang sendiri lewat parsing argumen atau protokol
buatan.

Cuttlefish, yang menjalankan crosvm di Linux, tetap tidak memakai vsock untuk kontrol:
ia memultipleks virtio-console menjadi kanal bernomor tetap (`/dev/hvc0` untuk kernel log,
`/dev/hvc2` untuk logcat, dan seterusnya).

## Keputusan

Dua bidang kendali dipisahkan menurut pemiliknya.

**1. Host ↔ guest: virtio-console yang dimultipleks, nomor kanal tetap.**

| Kanal guest | Isi | Arah |
|---|---|---|
| `hvc0` | kernel log | guest → host |
| `hvc1` | konsol serial darurat | dua arah |
| `hvc2` | `logcat` | guest → host |
| `hvc3` | RPC agent (framing panjang + skema) | dua arah |
| `hvc4` | event (boot selesai, app start/stop, fokus) | guest → host |

Nomor kanal adalah kontrak, bukan detail implementasi: ia harus sama di setiap rilis, karena
urutan penomoran perangkat PCI dapat bergeser bila perangkat lain ditambah.

**2. Host ↔ VMM: `crosvm_control`, bukan CLI.**

Pause, resume, snapshot, dan pengaturan balloon memakai `crosvm_control.h` yang dihasilkan
dari build crosvm yang kita tautkan. Tidak ada parsing output CLI.

**3. Tidak ada vsock di jalur wajib.**

Vsock boleh ditambahkan kemudian sebagai jalur tambahan untuk Linux, tetapi tidak boleh
menjadi satu-satunya jalur untuk fitur apa pun.

## Konsekuensi

- Protokol RPC di `hvc3` harus punya framing sendiri (panjang + checksum), karena
  virtio-console adalah byte stream tanpa batas pesan.
- `hvc3` tidak punya konsep "koneksi" seperti socket: satu kanal, banyak permintaan
  berjalan, sehingga ID korelasi wajib ada di setiap pesan.
- `adb` ke guest tidak lagi lewat vsock. Untuk M1, `adb` dipakai lewat TCP di dalam NAT
  slirp (`adb connect 127.0.0.1:<port>`), dan hanya mendengarkan di loopback host.
- Tes L2 (protokol tanpa VM) menjadi lebih penting, bukan lebih ringan: framing pada byte
  stream adalah tempat bug paling mudah bersembunyi.
- `hvc` tersedia di kedua hypervisor tanpa konfigurasi tambahan, sehingga M0 tidak lagi
  bergantung pada vsock yang belum tentu ada di Windows.
- Dokumen desain §1, §3, dan §6 diperbarui; R14 ditambahkan ke daftar persyaratan turunan.

## Catatan implementasi (2026-12-01, crosvm `80376d9`)

Mekanisme yang tersedia di CLI crosvm pada pin tersebut:

```text
--serial hardware=virtio-console,num=N,name=hvc<N-1>,type=file,path=PATH
```

- Tidak ada flag `--virtio-console`. Lima kanal dibuat dengan lima `--serial`.
- `num` **diterima** sampai `num=5` (bahkan `num=9`) oleh parser; teks bantuan
  `num=(1,2,3,4)` bukan validator. Sumber: `run --help` dan uji parser di
  [`docs/reference/crosvm-flags.md`](../reference/crosvm-flags.md) §4.
- Klaim `/dev/hvc{num-1}` baru bersandar pada kode (`arch/src/serial.rs:214`).
  Urutan port di guest ditentukan oleh enumerasi driver, bukan oleh `num`. Karena itu
  Tugas 6 **wajib** mencocokkan `num` dengan `/dev/hvc*` sebelum `hvc3` dipakai
  sebagai kanal RPC.
- Bila pencocokan itu gagal, ADR ini tidak diubah diam-diam: tulis temuan di berkas
  bukti dan usulkan satu kanal dengan id aliran, sesuai rencana M0 Tugas 6 Langkah 4.
