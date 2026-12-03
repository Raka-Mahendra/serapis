#!/usr/bin/env bash
# Linux host check for M0.
#
# This script does not change the system: it checks, prints the result, and prints
# the fix commands. It is written that way because the M0 plan demands commands a
# human can read, not an installer that hides what it changes.
#
# Usage:
#   ./tools/m0/preflight-linux.sh
#
# Exits 0 when the host is ready to run Task 1, 1 when a requirement fails.

set -uo pipefail

status=0
ok()   { printf '  ok     %s\n' "$1"; }
bad()  { printf '  FAIL   %s\n' "$1"; status=1; }
note() { printf '  note   %s\n' "$1"; }

echo "== Identity =="
printf '  kernel  %s\n' "$(uname -r)"
printf '  arch    %s\n' "$(uname -m)"
printf '  distro  %s\n' "$(. /etc/os-release 2>/dev/null && printf '%s' "${PRETTY_NAME:-unknown}" || printf 'unknown')"
printf '  cpu     %s threads\n' "$(nproc)"
printf '  workdir %s\n' "$(pwd)"

echo
echo "== Virtualization =="
if [[ "$(uname -m)" == "x86_64" ]]; then
    ok "x86_64 architecture"
else
    bad "architecture $(uname -m); M0 and v1 are x86_64 only"
fi

if grep -qE 'vmx|svm' /proc/cpuinfo 2>/dev/null; then
    ok "CPU reports vmx/svm"
else
    bad "CPU does not report vmx/svm; enable VT-x/AMD-V in the BIOS"
fi

if [[ -e /dev/kvm ]]; then
    if [[ -r /dev/kvm && -w /dev/kvm ]]; then
        ok "/dev/kvm is readable and writable"
    else
        bad "/dev/kvm exists but is not readable/writable; add the user to the kvm group"
    fi
else
    bad "/dev/kvm does not exist; enable virtualization, or nested virtualization if this is a VM"
fi

echo
echo "== Resources =="
mem_gb=$(( $(awk '/MemTotal/ {print $2}' /proc/meminfo) / 1024 / 1024 ))
if (( mem_gb >= 16 )); then
    ok "RAM ${mem_gb} GB"
else
    note "RAM ${mem_gb} GB; the plan asks for 16 GB. Lower --mem to 2048 and record it as a limitation"
fi

avail_gb=$(df -Pk . | awk 'NR == 2 {print int($4 / 1024 / 1024)}')
if (( avail_gb >= 60 )); then
    ok "free disk ${avail_gb} GB in $(pwd)"
else
    bad "free disk ${avail_gb} GB in $(pwd); move run/ to another disk"
fi

echo
echo "== Tools =="
for tool in git curl python3 cargo adb; do
    if command -v "$tool" >/dev/null 2>&1; then
        ok "$tool: $("$tool" --version 2>&1 | head -1)"
    else
        bad "$tool is missing"
    fi
done

if command -v socat >/dev/null 2>&1; then
    ok "socat is present"
else
    note "socat is missing; not required, Task 6 uses --serial type=file"
fi

for tool in xdotool import; do
    if command -v "$tool" >/dev/null 2>&1; then
        ok "$tool is present"
    else
        note "$tool is missing; Task 8 needs it to prove the window is not black"
    fi
done

echo
if (( status == 0 )); then
    echo "The host is ready for M0 Task 1."
else
    cat <<'HELP'
Fixes that are usually needed:
  Debian/Ubuntu : sudo apt install -y git curl python3 build-essential pkg-config libssl-dev adb socat xdotool imagemagick
  Fedora        : sudo dnf install -y git curl python3 gcc gcc-c++ make pkgconf-pkg-config openssl-devel android-tools socat xdotool ImageMagick
  Arch          : sudo pacman -S --needed git curl python gcc pkgconf openssl android-tools socat xdotool imagemagick
  Rust          : curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  /dev/kvm      : enable VT-x/AMD-V, then sudo usermod -aG kvm "$USER" and log in again
HELP
fi

exit "$status"
