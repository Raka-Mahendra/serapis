#!/bin/bash
# Boot the AOSP x86_64 image with the pinned crosvm, using composite disks that
# Serapis assembles itself.
#
# This reproduces Cuttlefish's boot mechanism, not its boot result. U-Boot loads
# the kernel from the composite disk, then AVB asks virtio-console port 11 for the
# device lock state. Cuttlefish answers that through secure_env (-oemlock_impl=tpm);
# this script has no responder, so the run is expected to stop at the oemlock read.
# Evidence of both behaviours: docs/evidence/2026-12-01-m0-linux.md section 8.8.
#
# Environment: MEM (MiB), CPUS, WAIT (seconds), MODE=nogpu|gpu, CF, IMGS, TOOL.
set -u

CF=${CF:-$HOME/cf/cuttlefish/instances/cvd-1}
IMGS=${IMGS:-$HOME/cf}
T8=${T8:-/tmp/serapis-t8}
CROSVM=${CROSVM:-$HOME/src/crosvm/target/release/crosvm}
TOOL=${TOOL:-$(dirname "$0")/composite_disk.py}
MEM=${MEM:-2048}
CPUS=${CPUS:-4}
WAIT=${WAIT:-420}
MODE=${MODE:-nogpu}

rm -rf "$T8"
mkdir -p "$T8"
truncate -s 512M "$T8/sdcard.img"

echo "=== 1. copy the GPT headers, footers and small partition images ==="
cp "$CF/os_composite_gpt_header.img" "$CF/os_composite_gpt_footer.img" \
   "$CF/persistent_composite_gpt_header.img" "$CF/persistent_composite_gpt_footer.img" \
   "$CF/misc.img" "$CF/metadata.img" "$CF/uboot_env.img" \
   "$CF/persistent_vbmeta.img" "$CF/internal/factory_reset_protected.img" \
   "$CF/internal/bootconfig" "$CF/pflash.img" "$T8/" || exit 1

echo "=== 2. build the OS composite disk with the Serapis tool ==="
python3 "$TOOL" build \
  --gpt-header "$T8/os_composite_gpt_header.img" \
  --gpt-footer "$T8/os_composite_gpt_footer.img" \
  --partition "misc=$T8/misc.img:rw" \
  --partition "boot_a=$IMGS/boot.img:ro" \
  --partition "boot_b=$IMGS/boot.img:ro" \
  --partition "init_boot_a=$IMGS/init_boot.img:ro" \
  --partition "init_boot_b=$IMGS/init_boot.img:ro" \
  --partition "vendor_boot_a=$IMGS/vendor_boot.img:ro" \
  --partition "vendor_boot_b=$IMGS/vendor_boot.img:ro" \
  --partition "vbmeta_a=$IMGS/vbmeta.img:ro" \
  --partition "vbmeta_b=$IMGS/vbmeta.img:ro" \
  --partition "vbmeta_system_a=$IMGS/vbmeta_system.img:ro" \
  --partition "vbmeta_system_b=$IMGS/vbmeta_system.img:ro" \
  --partition "vbmeta_vendor_dlkm_a=$IMGS/vbmeta_vendor_dlkm.img:ro" \
  --partition "vbmeta_vendor_dlkm_b=$IMGS/vbmeta_vendor_dlkm.img:ro" \
  --partition "vbmeta_system_dlkm_a=$IMGS/vbmeta_system_dlkm.img:ro" \
  --partition "vbmeta_system_dlkm_b=$IMGS/vbmeta_system_dlkm.img:ro" \
  --partition "super=$IMGS/super.img:ro" \
  --partition "userdata=$IMGS/userdata.img:rw" \
  --partition "metadata=$T8/metadata.img:rw" \
  --out "$T8/os_composite.img" || exit 1

echo "=== 3. build the persistent composite disk ==="
python3 "$TOOL" build \
  --gpt-header "$T8/persistent_composite_gpt_header.img" \
  --gpt-footer "$T8/persistent_composite_gpt_footer.img" \
  --partition "uboot_env=$T8/uboot_env.img:rw" \
  --partition "vbmeta=$T8/persistent_vbmeta.img:rw" \
  --partition "frp=$T8/factory_reset_protected.img:rw" \
  --partition "bootconfig=$T8/bootconfig:rw" \
  --out "$T8/persistent_composite.img" || exit 1

echo "=== 4. writable qcow2 overlay, same size as the OS disk ==="
"$CROSVM" create_qcow2 "$T8/overlay.img" --backing-file "$T8/os_composite.img" || exit 1
ls -l "$T8/overlay.img"

echo
echo "=== 5. launching: mem=${MEM}M cpus=$CPUS mode=$MODE ==="
START=$(date +%s)
GPU_ARGS=()
if [ "$MODE" = "gpu" ]; then
  GPU_ARGS=(--gpu "displays=[[mode=windowed[720,1280]]],backend=gfxstream" \
            --x-display ":99" --disable-sandbox --wayland-sock "$T8/frames.sock")
fi

# Cuttlefish gives U-Boot twenty virtio-console ports. Port 11 is oemlock, which
# AVB asks for the device lock state; without it U-Boot cannot verify the env and
# resets. Presence is tested here with a sink, not a responder.
SERIAL_ARGS=(--serial "hardware=virtio-console,num=1,name=hvc0,type=file,path=$T8/hvc0.log,console=true")
for n in $(seq 2 20); do
  case "$n" in
    3) SERIAL_ARGS+=(--serial "hardware=virtio-console,num=3,type=file,path=$T8/logcat.log") ;;
    19|20) SERIAL_ARGS+=(--serial "hardware=virtio-console,num=$n,type=file,path=$T8/sensors$n.log") ;;
    *) SERIAL_ARGS+=(--serial "hardware=virtio-console,num=$n,type=sink") ;;
  esac
done

timeout "$WAIT" "$CROSVM" run \
  --bios="$HOME/cf/etc/bootloader_x86_64/bootloader.crosvm" \
  --block="path=$T8/overlay.img" \
  --block="path=$T8/persistent_composite.img" \
  --block="path=$T8/sdcard.img" \
  --pflash="$T8/pflash.img" \
  --mem="$MEM" \
  --cpus="$CPUS" \
  --no-usb \
  --no-smt \
  --vsock=cid=3 \
  --serial="hardware=serial,num=1,type=file,path=$T8/earlycon.log,earlycon=true" \
  "${SERIAL_ARGS[@]}" \
  "${GPU_ARGS[@]}" \
  > "$T8/crosvm.log" 2>&1
RC=$?
END=$(date +%s)

echo "crosvm exit=$RC after $((END - START))s"
echo
echo "=== log sizes ==="
ls -l "$T8"/*.log 2>/dev/null
echo
echo "=== boot markers (hvc0) ==="
for pat in boot_completed SurfaceFlinger zygote 'init:' 'Android '; do
  count=$(grep -ac "$pat" "$T8/hvc0.log" 2>/dev/null) || count=0
  printf '%-18s %s\n' "$pat" "$count"
done
echo
echo "=== last 25 lines of hvc0 ==="
tail -n 25 "$T8/hvc0.log" 2>/dev/null
echo
echo "=== last 25 lines of earlycon ==="
tail -n 25 "$T8/earlycon.log" 2>/dev/null
echo
echo "=== crosvm stderr tail ==="
tail -n 15 "$T8/crosvm.log" 2>/dev/null

echo
echo "=== verdict ==="
if grep -aq 'Reading 8 bytes from virtio-console#10' "$T8/earlycon.log" 2>/dev/null; then
  echo "BLOCKED: U-Boot asked virtio-console 11 (oemlock) for the lock state and got no responder."
elif grep -aq 'boot_completed' "$T8/hvc0.log" 2>/dev/null; then
  echo "BOOTED: boot_completed is in hvc0."
else
  echo "UNKNOWN: neither the oemlock request nor boot_completed was seen. Read the logs."
fi
