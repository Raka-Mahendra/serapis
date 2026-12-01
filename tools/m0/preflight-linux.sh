#!/usr/bin/env bash
# Pemeriksaan host Linux untuk M0.
#
# Skrip ini tidak mengubah sistem: ia memeriksa, mencetak hasil, dan mencetak
# perintah perbaikan. Dipilih begitu karena rencana M0 menuntut perintah yang
# bisa dibaca, bukan installer yang menyembunyikan apa yang ia ubah.
#
# Pemakaian:
#   ./tools/m0/preflight-linux.sh
#
# Keluar 0 bila host siap menjalankan Tugas 1, 1 bila ada syarat yang gagal.

set -uo pipefail

status=0
ok()   { printf '  ok     %s\n' "$1"; }
bad()  { printf '  GAGAL  %s\n' "$1"; status=1; }
note() { printf '  catat  %s\n' "$1"; }

echo "== Identitas =="
printf '  kernel  %s\n' "$(uname -r)"
printf '  arch    %s\n' "$(uname -m)"
printf '  distro  %s\n' "$(. /etc/os-release 2>/dev/null && printf '%s' "${PRETTY_NAME:-tidak diketahui}" || printf 'tidak diketahui')"
printf '  cpu     %s thread\n' "$(nproc)"
printf '  direktori kerja %s\n' "$(pwd)"

echo
echo "== Virtualisasi =="
if [[ "$(uname -m)" == "x86_64" ]]; then
    ok "arsitektur x86_64"
else
    bad "arsitektur $(uname -m); M0 dan v1 hanya x86_64"
fi

if grep -qE 'vmx|svm' /proc/cpuinfo 2>/dev/null; then
    ok "CPU melaporkan vmx/svm"
else
    bad "CPU tidak melaporkan vmx/svm; aktifkan VT-x/AMD-V di BIOS"
fi

if [[ -e /dev/kvm ]]; then
    if [[ -r /dev/kvm && -w /dev/kvm ]]; then
        ok "/dev/kvm bisa dibaca dan ditulis"
    else
        bad "/dev/kvm ada tetapi tidak bisa dibaca/ditulis; tambahkan pengguna ke grup kvm"
    fi
else
    bad "/dev/kvm tidak ada; aktifkan virtualisasi, atau nested virtualization bila ini VM"
fi

echo
echo "== Sumber daya =="
mem_gb=$(( $(awk '/MemTotal/ {print $2}' /proc/meminfo) / 1024 / 1024 ))
if (( mem_gb >= 16 )); then
    ok "RAM ${mem_gb} GB"
else
    note "RAM ${mem_gb} GB; rencana meminta 16 GB. Turunkan --mem ke 2048 dan catat sebagai keterbatasan"
fi

avail_gb=$(df -Pk . | awk 'NR == 2 {print int($4 / 1024 / 1024)}')
if (( avail_gb >= 60 )); then
    ok "disk bebas ${avail_gb} GB di $(pwd)"
else
    bad "disk bebas ${avail_gb} GB di $(pwd); pindahkan run/ ke disk lain"
fi

echo
echo "== Perkakas =="
for tool in git curl python3 cargo adb; do
    if command -v "$tool" >/dev/null 2>&1; then
        ok "$tool: $("$tool" --version 2>&1 | head -1)"
    else
        bad "$tool tidak ada"
    fi
done

if command -v socat >/dev/null 2>&1; then
    ok "socat ada"
else
    bad "socat tidak ada; dibutuhkan Tugas 6 bila --virtio-console memakai soket"
fi

for tool in xdotool import; do
    if command -v "$tool" >/dev/null 2>&1; then
        ok "$tool ada"
    else
        note "$tool tidak ada; dibutuhkan Tugas 8 untuk membuktikan jendela tidak hitam"
    fi
done

echo
if (( status == 0 )); then
    echo "Host siap untuk M0 Tugas 1."
else
    cat <<'SARAN'
Perbaikan yang biasa diperlukan:
  Debian/Ubuntu : sudo apt install -y git curl python3 build-essential pkg-config libssl-dev adb socat xdotool imagemagick
  Fedora        : sudo dnf install -y git curl python3 gcc gcc-c++ make pkgconf-pkg-config openssl-devel android-tools socat xdotool ImageMagick
  Arch          : sudo pacman -S --needed git curl python gcc pkgconf openssl android-tools socat xdotool imagemagick
  Rust          : curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  /dev/kvm      : aktifkan VT-x/AMD-V, lalu sudo usermod -aG kvm "$USER" dan login ulang
SARAN
fi

exit "$status"
