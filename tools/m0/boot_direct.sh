#!/bin/bash
# Boot the AOSP x86_64 image with the pinned crosvm by loading the kernel and
# initramfs directly, with no U-Boot and no Cuttlefish host services.
#
# Serapis builds both inputs itself:
#   serapis-m0 image build  -> kernel.bin, initramfs.img (vendor ramdisk plus a
#                              bootconfig section), super.raw
# and assembles the composite disks with tools/m0/composite_disk.py, exactly as
# boot_composite.sh does. The difference is the last step: no --bios, no
# --pflash, and the kernel is the trailing positional argument.
#
# The bootconfig that carries androidboot.* travels in the tail of the initramfs,
# not on --params, because a direct boot has no bootloader to append it.
#
# Environment: MEM (MiB), CPUS, WAIT (seconds), MODE=nogpu|gpu|2d, SERDIR, T8, CF,
# IMGS, CROSVM, TOOL, PARAMS.
set -u

CF=${CF:-$HOME/cf/cuttlefish/instances/cvd-1}
IMGS=${IMGS:-$HOME/cf}
T8=${T8:-/tmp/serapis-t8-direct}
SERDIR=${SERDIR:-/tmp/serapis-direct}
CROSVM=${CROSVM:-$HOME/src/crosvm/target/release/crosvm}
TOOL=${TOOL:-$(dirname "$0")/composite_disk.py}
MEM=${MEM:-2048}
CPUS=${CPUS:-4}
WAIT=${WAIT:-420}
MODE=${MODE:-nogpu}

# The same command line the working Cuttlefish run used, minus the parts the
# bootloader provided. crosvm appends console=ttynull, cgroup_disable=pressure,
# stack_depot_disable=on, bootconfig and panic=-1 itself.
PARAMS=${PARAMS:-"printk.devkmsg=on audit=1 panic=-1 8250.nr_uarts=1 binder.impl=rust \
cma=0 firmware_class.path=/vendor/etc/ loop.max_part=7 init=/init bootconfig \
console=hvc0 earlycon=uart8250,io,0x3f8"}

for f in "$SERDIR/kernel.bin" "$SERDIR/initramfs.img" "$SERDIR/super.raw"; do
  if [ ! -f "$f" ]; then
    echo "missing $f: run 'serapis-m0 image build --vendor $IMGS --out $SERDIR'" >&2
    exit 1
  fi
done

rm -rf "$T8"
mkdir -p "$T8"

echo "=== 1. copy the GPT headers, footers and small partition images ==="
cp "$CF/os_composite_gpt_header.img" "$CF/os_composite_gpt_footer.img" \
   "$CF/persistent_composite_gpt_header.img" "$CF/persistent_composite_gpt_footer.img" \
   "$CF/misc.img" "$CF/metadata.img" "$CF/uboot_env.img" \
   "$CF/persistent_vbmeta.img" "$CF/internal/factory_reset_protected.img" \
   "$CF/internal/bootconfig" "$T8/" || exit 1

echo "=== 2. build the OS composite disk ==="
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
  --partition "super=$SERDIR/super.raw:ro" \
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

echo "=== 4. writable qcow2 overlay over the OS composite disk ==="
"$CROSVM" create_qcow2 "$T8/overlay.img" --backing-file "$T8/os_composite.img" || exit 1

echo
START=$(date +%s)
GPU_ARGS=()
case "$MODE" in
  gpu)
    GPU_ARGS=(--gpu "displays=[[mode=windowed[720,1280]]],backend=gfxstream" \
              --x-display ":99" --disable-sandbox)
    ;;
  2d)
    # crosvm's 2D backend needs no host GLES, which gfxstream cannot load on a
    # machine with no GPU. It still gives the guest a virtio-gpu device, so the
    # gralloc HAL and SurfaceFlinger come up.
    GPU_ARGS=(--gpu "displays=[[mode=windowed[720,1280]]],backend=2d" \
              --x-display ":99" --disable-sandbox)
    ;;
  nogpu)
    ;;
  *)
    echo "unknown MODE: $MODE (use nogpu, 2d or gpu)" >&2
    exit 1
    ;;
esac

echo "=== 4b. sensors host responder on console 19 (control) and 20 (data) ==="
mkfifo -m 660 "$T8/sensors_control.out" "$T8/sensors_control.in" \
            "$T8/sensors_data.out" "$T8/sensors_data.in" || {
  echo "could not create the sensors FIFOs under $T8" >&2
  exit 1
}
python3 "$(dirname "$0")/sensors_host.py" \
  "$T8/sensors_control.out" "$T8/sensors_control.in" \
  "$T8/sensors_data.out" "$T8/sensors_data.in" \
  > "$T8/sensors_host.log" 2>&1 &
SENSORS_PID=$!
trap 'kill "$SENSORS_PID" 2>/dev/null' EXIT INT TERM
sleep 1
if ! kill -0 "$SENSORS_PID" 2>/dev/null; then
  echo "sensors responder exited; see $T8/sensors_host.log" >&2
  exit 1
fi

# The guest sees /dev/hvcN in virtio-console port order, not by the num= value:
# the kernel numbers the ports as crosvm advertises them. The guest sub-HAL
# opens /dev/hvc18 for control and /dev/hvc19 for data, so every index up to 19
# has to exist. Cuttlefish creates all twenty ports for this reason. Unused ports
# are sinks.
SERIAL_ARGS=()
for n in $(seq 1 20); do
  case "$n" in
    1)
      SERIAL_ARGS+=(--serial "hardware=virtio-console,num=1,name=hvc0,type=file,path=$T8/hvc0.log,console=true")
      ;;
    3)
      SERIAL_ARGS+=(--serial "hardware=virtio-console,num=3,type=file,path=$T8/logcat.log")
      ;;
    19)
      SERIAL_ARGS+=(--serial "hardware=virtio-console,num=19,type=file,path=$T8/sensors_control.out,input=$T8/sensors_control.in")
      ;;
    20)
      SERIAL_ARGS+=(--serial "hardware=virtio-console,num=20,type=file,path=$T8/sensors_data.out,input=$T8/sensors_data.in")
      ;;
    *)
      SERIAL_ARGS+=(--serial "hardware=virtio-console,num=$n,type=sink")
      ;;
  esac
done

echo "=== 5. launching: mem=${MEM}M cpus=$CPUS mode=$MODE (direct kernel boot) ==="
timeout "$WAIT" "$CROSVM" run \
  --block "path=$T8/overlay.img" \
  --block "path=$T8/persistent_composite.img" \
  --mem "$MEM" \
  --cpus "$CPUS" \
  --no-usb \
  --no-smt \
  --vsock cid=3 \
  --serial "hardware=serial,num=1,type=file,path=$T8/earlycon.log,earlycon=true" \
  "${SERIAL_ARGS[@]}" \
  "${GPU_ARGS[@]}" \
  --params "$PARAMS" \
  --initrd "$SERDIR/initramfs.img" \
  "$SERDIR/kernel.bin" \
  > "$T8/crosvm.log" 2>&1
RC=$?
kill "$SENSORS_PID" 2>/dev/null
END=$(date +%s)

echo "crosvm exit=$RC after $((END - START))s"
echo
echo "=== boot markers (hvc0) ==="
for pat in boot_completed SurfaceFlinger zygote 'init:' 'Android '; do
  count=$(grep -ac "$pat" "$T8/hvc0.log" 2>/dev/null) || count=0
  printf '%-18s %s\n' "$pat" "$count"
done
echo
echo "=== last 30 lines of hvc0 ==="
tail -n 30 "$T8/hvc0.log" 2>/dev/null
echo
echo "=== last 30 lines of earlycon ==="
tail -n 30 "$T8/earlycon.log" 2>/dev/null
echo
echo "=== crosvm stderr tail ==="
tail -n 20 "$T8/crosvm.log" 2>/dev/null
echo
echo "=== sensors host log ==="
tail -n 20 "$T8/sensors_host.log" 2>/dev/null

echo
echo "=== verdict ==="
if grep -aq 'boot_completed' "$T8/hvc0.log" 2>/dev/null; then
  echo "BOOTED: boot_completed is in hvc0."
elif grep -aq 'Booting the kernel' "$T8/earlycon.log" 2>/dev/null; then
  echo "KERNEL: the decompressor ran and jumped into the kernel; guest did not finish."
elif grep -aq 'Decompressing Linux' "$T8/earlycon.log" 2>/dev/null; then
  echo "DECOMPRESS: still extracting; read earlycon."
else
  echo "UNKNOWN: read the logs."
fi
