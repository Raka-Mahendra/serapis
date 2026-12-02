# Cuttlefish sensors protocol: reverse-engineering findings

| Field | Value |
|---|---|
| Date | 2026-12-02 |
| Project | Serapis (Android compatibility layer) |
| Scope | The guest to host sensors transport used by the Cuttlefish virtual sensors HAL |
| Method | AOSP gitiles sources, the `google/android-cuttlefish` repository, and read-only inspection of the `serapis-vm` test host |
| Output | One file, this document |

## 0. Version reconciliation (read this first)

The brief names "Cuttlefish AOSP 15". The concrete guest images on the test host are Android 17 (SDK 37), and the shipped Cuttlefish instance wires the newer two-channel sensors transport. Both layouts are documented below; the Android 17 layout is the one that the observed guest actually expects.

| Claim | Observed | Evidence |
|---|---|---|
| Serapis boots an AOSP 15 guest | Guest reports `ro.build.version.release=17`, `ro.build.version.sdk=37` | `/home/serapis/serapis/run/m0-boot/stage/system/build.prop` (test host artifact) |
| Shipped reference is AOSP 15 | Guest fingerprint is `generic/aosp_cf_x86_64_only_phone/vsoc_x86_64_only:17/CP2A.260605.016/16968706:userdebug/test-keys` | `/home/serapis/cf/cuttlefish_runtime/logs/logcat` line 12-01 14:55:57.962 (test host artifact) |
| Transport is single channel | Shipped crosvm has `num=19` sensors control and `num=20` sensors data, and the guest image contains `/dev/hvc18` and `/dev/hvc19` | `/home/serapis/serapis/run/cf-crosvm-argv.txt`; `strings` of `/home/serapis/cf/super.img` (test host artifacts) |

Consequence: the framing, the command strings, and the handshake are identical across versions, but the channel count and channel numbers differ. A host implementation must match the guest image it boots.

## 1. Where the guest sensors HAL lives (Q1)

The guest side has two layers: the AIDL "multihal" service, and one HIDL sub-HAL shared object loaded by that service. On Cuttlefish the sub-HAL is `android.hardware.sensors@2.1-impl.cuttlefish.so`, built from the Goldfish sources.

### 1.1 The AIDL service (the `vendor.sensors-hal-multihal` process)

| Item | Path | Source |
|---|---|---|
| Repo | `platform/hardware/interfaces` | [AOSP gitiles root](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/) |
| Directory | `sensors/aidl/multihal/` | [sensors/aidl/multihal](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/) |
| Binary source | `sensors/aidl/multihal/service.cpp` | [service.cpp](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/service.cpp) |
| Build file | `sensors/aidl/multihal/Android.bp` | [Android.bp](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/Android.bp) |
| Init rc | `sensors/aidl/multihal/android.hardware.sensors-service-multihal.rc` | [rc file](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/android.hardware.sensors-service-multihal.rc) |
| VINTF fragment | `sensors/aidl/multihal/android.hardware.sensors-multihal.xml` | [xml](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/android.hardware.sensors-multihal.xml) |
| HAL proxy | `sensors/aidl/default/multihal/HalProxyAidl.cpp` and `HalProxyAidl.h` | [HalProxyAidl.cpp](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/default/multihal/HalProxyAidl.cpp) |

The build file names the binary `android.hardware.sensors-service.multihal` and installs it under `relative_install_path: "hw"`, so the final path is `/vendor/bin/hw/android.hardware.sensors-service.multihal`. The rc declares the init service name:

```text
service vendor.sensors-hal-multihal /vendor/bin/hw/android.hardware.sensors-service.multihal
    class hal
    user system
    group system wakelock context_hub input uhid
    task_profiles ServiceCapacityLow
    capabilities BLOCK_SUSPEND
    rlimit rtprio 10 10
```

Source: [android.hardware.sensors-service-multihal.rc](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/android.hardware.sensors-service-multihal.rc). The shipped guest confirms both strings: init parsed `/vendor/etc/init/android.hardware.sensors-service-multihal.rc` and started `vendor.sensors-hal-multihal` (`/home/serapis/cf/cuttlefish_runtime/logs/kernel.log` lines 945 and 2835, test host artifacts).

### 1.2 The sub-HAL (the code that talks to the host)

| Item | Path | Source |
|---|---|---|
| Repo | `device/generic/goldfish` | [AOSP gitiles root](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/) |
| Directory (Android 15) | `sensors/` | [sensors/](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/) |
| Directory (main) | `hals/sensors/` | [hals/sensors/](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/main/hals/sensors/) |
| Core | `multihal_sensors.cpp` | [multihal_sensors.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors.cpp) |
| Event parser | `multihal_sensors_qemu.cpp` | [multihal_sensors_qemu.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors_qemu.cpp) |
| Listener loop | `multihal_sensors_epoll.cpp` | [multihal_sensors_epoll.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors_epoll.cpp) |
| Header | `include/multihal_sensors.h` | [multihal_sensors.h](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/include/multihal_sensors.h) |

### 1.3 The Cuttlefish packaging of the sub-HAL

| Item | Path | Source |
|---|---|---|
| Repo | `device/google/cuttlefish` | [AOSP gitiles root](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/) |
| Directory | `shared/sensors/multihal/` | [shared/sensors/multihal](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/) |
| Build file | `shared/sensors/multihal/Android.bp` | [Android.bp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/Android.bp) |
| Entry point | `shared/sensors/multihal/entry.cpp` | [entry.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/entry.cpp) |
| Sub-HAL list | `shared/sensors/multihal/hals.conf` | [hals.conf](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/hals.conf) |
| Product glue | `shared/sensors/device_vendor.mk` | [device_vendor.mk](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/device_vendor.mk) |

`hals.conf` contains exactly one line, `android.hardware.sensors@2.1-impl.cuttlefish.so`. `Android.bp` sets `-DLOG_TAG=\"android.hardware.sensors@2.1-impl.cuttlefish\"`, which is the log tag seen in the shipped guest logcat (`MultihalSensors:85`).

### 1.4 Install paths and runtime confirmation

| Installed path | Installed by | Runtime evidence |
|---|---|---|
| `/vendor/bin/hw/android.hardware.sensors-service.multihal` | `sensors/aidl/multihal/Android.bp` | init started the service (kernel.log line 2835) |
| `/vendor/etc/init/android.hardware.sensors-service-multihal.rc` | `init_rc` in the same build file | init parsed the file (kernel.log line 945) |
| `/vendor/etc/sensors/hals.conf` | Cuttlefish product packaging | the sub-HAL loaded (mask printed) before `/odm/etc/sensors/hals.conf` failed |
| `/vendor/lib64/hw/android.hardware.sensors@2.1-impl.cuttlefish.so` | `shared/sensors/multihal` | log tag `android.hardware.sensors@2.1-impl.cuttlefish` |

The shipped logcat shows the exact sequence for a healthy boot (`/home/serapis/cf/cuttlefish_runtime/logs/logcat` lines 4504 to 4514, test host artifacts): `MultihalSensors:85: host sensors mask=1f7, available sensors mask=1f7`, then `SensorsMultiHal: Failed to load subHal config file: /odm/etc/sensors/hals.conf`, then servicemanager finds `android.hardware.sensors.ISensors/default`.

## 2. Where the Cuttlefish host half lives (Q2)

The flags `-sensors_fd_in` and `-sensors_fd_out` do not exist in AOSP or in `google/android-cuttlefish`. A GitHub code search for each name returns zero results (checked 2026-12-02). The real flag names are different per version.

| Version | Host process | Flags that carry the transport | FIFOs |
|---|---|---|---|
| AOSP 15 | WebRTC frontend (`WebRtcBinary`) | `--sensors_in_fd`, `--sensors_out_fd` | `sensors_fifo_vm.in`, `sensors_fifo_vm.out` |
| Android 17 / shipped | dedicated `sensors_simulator` binary | `--control_from_guest_fd`, `--control_to_guest_fd`, `--data_from_guest_fd`, `--data_to_guest_fd`, `--webrtc_fd`, `--kernel_events_fd`, `--device_type` | `sensors_control_fifo_vm.in/.out`, `sensors_data_fifo_vm.in/.out` |

### 2.1 AOSP 15 host wiring

`StreamerSockets` creates the FIFOs and appends the two fd flags to the WebRTC command; `sensors_fifo_vm.in` is host to guest and `sensors_fifo_vm.out` is guest to host.

| File | Role | Source |
|---|---|---|
| `host/commands/run_cvd/launch/streamer.cpp` | creates the FIFOs and adds `--sensors_in_fd` and `--sensors_out_fd` | [streamer.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/host/commands/run_cvd/launch/streamer.cpp) |
| `host/frontend/webrtc/main.cpp` | declares the two flags | [main.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/host/frontend/webrtc/main.cpp) |
| `host/frontend/webrtc/sensors_simulator.cpp` | computes accelerometer, magnetometer, gyroscope from a rotation vector | [sensors_simulator.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/host/frontend/webrtc/sensors_simulator.cpp) |

### 2.2 Android 17 and shipped host wiring

The shipped host runs a standalone process, `/home/serapis/cf/bin/sensors_simulator`, started by `run_cvd`. Its flags and FIFOs are the two-channel form. The matching upstream source is the standalone repository.

| File | Role | Source |
|---|---|---|
| `base/cvd/cuttlefish/host/commands/sensors_simulator/main.cpp` | process entry, defines the fd flags, runs the webrtc request loop | [main.cpp](https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/commands/sensors_simulator/main.cpp) |
| `base/cvd/cuttlefish/host/commands/sensors_simulator/sensors_hal_proxy.cpp` | serves `list-sensors`, formats data lines, reports on the data channel | [sensors_hal_proxy.cpp](https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/commands/sensors_simulator/sensors_hal_proxy.cpp) |
| `base/cvd/cuttlefish/host/commands/sensors_simulator/sensors_simulator.cpp` | sensor physics and serialisation | [sensors_simulator.cpp](https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/commands/sensors_simulator/sensors_simulator.cpp) |
| `base/cvd/cuttlefish/host/commands/run_cvd/launch/sensors_simulator.cpp` | creates the FIFOs and starts the process | [launch/sensors_simulator.cpp](https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/commands/run_cvd/launch/sensors_simulator.cpp) |

The shipped `launcher.log` confirms these exact arguments (`/home/serapis/cf/cuttlefish_runtime/logs/launcher.log` lines 924 to 935, test host artifact): `--control_from_guest_fd=48`, `--control_to_guest_fd=49`, `--data_from_guest_fd=50`, `--data_to_guest_fd=51`, `--webrtc_fd=52`.

The `-sensors_fd=145` line at `launcher.log` line 770 is not the HAL transport. It sits in the argument block of the WebRTC process (next to `-rotary_fd`, `-keyboard_fd`, `-client_dir`), so it is the WebRTC side input, not a run_cvd or assemble_cvd sensors flag.

## 3. Transport and console numbering (Q3)

The transport is virtio-console, not vsock, and not a file descriptor passed into the guest. The host file descriptors are passed only to the host child process (`sensors_simulator` or `webrtc`); the guest sees ordinary virtio-console ports under `/dev/hvcN`.

### 3.1 Exact mapping

| Version | Host FIFO pair | crosvm argument | Guest device | Source |
|---|---|---|---|---|
| AOSP 15 | `sensors_fifo_vm.out` and `.in` | one bidirectional HVC | `/dev/hvc13` | `host/libs/vm_manager/crosvm_manager.cpp` comment `/dev/hvc13 = sensors` ([crosvm_manager.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/host/libs/vm_manager/crosvm_manager.cpp)); `entry.cpp` opens `"/dev/hvc13"` ([entry.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/entry.cpp)) |
| Android 17 / shipped, control | `sensors_control_fifo_vm.out` and `.in` | `--serial hardware=virtio-console,num=19,...` | `/dev/hvc18` | `crosvm_manager.cpp` comment `/dev/hvc18 = sensors control` ([crosvm_manager.cpp](https://github.com/google/android-cuttlefish/blob/main/base/cvd/cuttlefish/host/libs/vm_manager/crosvm_manager.cpp)); shipped argv |
| Android 17 / shipped, data | `sensors_data_fifo_vm.out` and `.in` | `--serial hardware=virtio-console,num=20,...` | `/dev/hvc19` | `crosvm_manager.cpp` comment `/dev/hvc19 = sensors data`; shipped argv |

The shipped crosvm argv is `/home/serapis/serapis/run/cf-crosvm-argv.txt` (test host artifact). It contains `--serial=hardware=virtio-console,num=19,type=file,path=.../sensors_control_fifo_vm.out,input=.../sensors_control_fifo_vm.in` and the matching `num=20` data line. The shipped guest image contains `/dev/hvc18 0660 system system` and `/dev/hvc19 0660 system system` (`strings` of `/home/serapis/cf/super.img`, test host artifact).

### 3.2 The `num=N` to `/dev/hvcN-1` rule

crosvm maps the 1-based `--serial num=N` to guest `/dev/hvc{N-1}`. The Serapis crosvm flag reference records the code site `arch/src/serial.rs:214` with `format!("hvc{}", num - 1)` (`docs/reference/crosvm-flags.md` in this repository, section 4). The standard channels confirm it: `num=1` is the kernel console `/dev/hvc0`, and the shipped `num=13` NFC port is `/dev/hvc12`, which matches the AOSP 15 `hvc12 = NFC` comment.

Direction convention: in `AddHvcReadWrite(out, in)` and in `--serial path=OUT,input=IN`, the `path` (`.out` FIFO) is guest to host and the `input` (`.in` FIFO) is host to guest.

## 4. Wire format (Q4)

There is no protobuf and no flatbuffer. The frame header is a C struct and the payload is ASCII text.

### 4.1 Frame header

```c
struct RawMessage {
  uint32_t command : 31;
  bool is_response : 1;
  uint32_t payload_size;
  uint8_t payload[0];
};
```

Source: [`common/libs/transport/channel.h`](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/common/libs/transport/channel.h).

The header is 8 bytes on x86_64, followed by `payload_size` payload bytes. The sender writes `sizeof(RawMessage) + payload_size` bytes; the receiver reads the 8-byte header with `ReadExactBinary`, then reads exactly `payload_size` bytes ([`channel_sharedfd.cpp`](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/common/libs/transport/channel_sharedfd.cpp)). On little-endian x86_64 with GCC or Clang, word 0 decodes as `command = word0 & 0x7fffffff` and `is_response = word0 >> 31`; word 1 is `payload_size`. This bit placement is compiler-defined, so a Rust host should decode it explicitly and not rely on a byte-for-byte reinterpretation.

### 4.2 Command field values

| Direction | `command` | `is_response` | Notes |
|---|---|---|---|
| guest to host | `0` | `0` | the sub-HAL calls `CreateMessage(0, size)` for every request |
| host to guest | `2` (`kUpdateHal`) | `1` | the host calls `CreateMessage(cmd, true, size)`; the guest ignores the value |
| host internal, webrtc to simulator | `0` (`kUpdateRotationVec`), `1` (`kGetSensorsData`), `2` (`kUpdateHal`) | n/a | separate socket, not the guest channel |

Sources: `CreateMessage(0, size)` in [entry.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/android15-release/shared/sensors/multihal/entry.cpp); command constants in [`common/libs/sensors/sensors.h`](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/main/common/libs/sensors/sensors.h).

### 4.3 Guest to host messages

| Payload | When | Reply expected | Source |
|---|---|---|---|
| `list-sensors` | sub-HAL constructor, once per transport open | yes, a decimal mask | [multihal_sensors.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors.cpp) lines 67 to 80 |
| `time:<ns>` | listener thread start and after reconnect | no | [multihal_sensors_qemu.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors_qemu.cpp) `setSensorsGuestTime` |
| `set-delay:<ms>` | listener thread start, and on every `batch()` interval change | no | `multihal_sensors_qemu.cpp` `setSensorsUpdateIntervalMs` |
| `set:<name>:1` or `set:<name>:0` | listener thread start, for each available sensor | no | `multihal_sensors_qemu.cpp` `setSensorsReportingImpl` |

### 4.4 Host to guest messages

| Payload form | Meaning | Example |
|---|---|---|
| `<mask>\n` | reply to `list-sensors`, decimal, one unsigned integer | `503` |
| `<name>:<x>:<y>:<z>\n` | vector sensor sample | `acceleration:0:9.80665:0` |
| `<name>:<value>\n` | scalar sensor sample | `pressure:1013.25` |

The guest parser is `MultihalSensors::parseQemuSensorEventLocked` in `multihal_sensors_qemu.cpp`. It matches these prefixes: `acceleration`, `acceleration-uncalibrated`, `gyroscope`, `gyroscope-uncalibrated`, `orientation`, `magnetic`, `magnetic-uncalibrated`, `temperature`, `proximity`, `light`, `pressure`, `humidity`, `hinge-angle0`, `hinge-angle1`, `hinge-angle2`, `heart-rate`, `wrist-tilt`, `guest-sync`, `sync`. The parser tolerates the trailing newline because it uses `sscanf` after the prefix.

Sensor ids are the Goldfish ids, used as bit offsets in the mask: accelerometer 0, gyroscope 1, magnetic 2, pressure 7, uncalibrated magnetic 9, uncalibrated gyroscope 10, hinge angle 0 at 11, uncalibrated accelerometer 17, and the Cuttlefish-only rotation vector at 31. Source: [`common/libs/sensors/sensors.h`](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/main/common/libs/sensors/sensors.h).

### 4.5 Handshake sequence

| Step | Guest action | Host action |
|---|---|---|
| 1 | open the transport (`/dev/hvc13` in AOSP 15, `/dev/hvc18` and `/dev/hvc19` in Android 17) | have the virtio-console port and the FIFO ends open |
| 2 | `LOG_ALWAYS_FATAL_IF(!st->Ok())`, then send `list-sensors` with command 0 | read the frame, reply with `<mask>\n`, command 2, `is_response=1` |
| 3 | parse the mask with `sscanf("%u")`, keep `mask & ((1 << sensorCount) - 1)` | remember that the HAL activated |
| 4 | start the listener thread: send `time:<ns>`, `set-delay:<ms>`, then `set:<name>:1` for each available sensor | consume these frames; no reply |
| 5 | block in `epoll_wait` or `read` on the transport | stream `<name>:...` lines at the negotiated interval |

The mask printed by the shipped guest, `host sensors mask=1f7`, corresponds to bits 0, 1, 2, 4, 5, 6, 7, 8, which is the phone default set in `HostEnabledSensors` (accelerometer, gyroscope, magnetic, temperature, proximity, light, pressure, humidity).

## 5. What makes the guest HAL abort (Q5)

The abort is not a HAL init timeout. There is no timer in the sensors HAL. The abort comes from `LOG_ALWAYS_FATAL` and `LOG(FATAL)` checks in the sub-HAL, and it fires on an open failure or a failed handshake.

| Abort site | Condition | Source |
|---|---|---|
| `LOG_ALWAYS_FATAL_IF(!st->Ok(), "sensors transport is not opened")` | the transport fd is not open, for example `open("/dev/hvc13")` failed because the port does not exist | [multihal_sensors.cpp](https://android.googlesource.com/device/generic/goldfish/+/refs/heads/android15-release/sensors/multihal_sensors.cpp) lines 63 to 64 |
| `LOG_ALWAYS_FATAL_IF(st->Send("list-sensors", ...) < 0, "send ... failed")` | the write to the transport failed | same file, lines 69 to 70 |
| `LOG_ALWAYS_FATAL_IF(len < 0, "receive ... failed")` | the handshake read returned an error | same file, lines 73 to 75 |
| `LOG_ALWAYS_FATAL_IF(sscanf(buffer, "%u", ...) != 1, "Can't parse qemud response")` | the reply was empty (peer closed, `len == 0`) or not a number | same file, lines 79 to 80 |
| `LOG(FATAL) << "Could not connect to sensors: " << StrError()` | newer entry point, `open()` failed | [main entry.cpp](https://android.googlesource.com/device/google/cuttlefish/+/refs/heads/main/shared/sensors/multihal/entry.cpp) |
| `LOG(FATAL) << "Failed to drain FIFO: "` | newer entry point, drain of the FIFO failed | same main entry file |

`Ok()` is `console_sensors_fd_->IsOpen()`, so an `open()` failure aborts immediately in the `MultihalSensors` constructor. The constructor runs while `HalProxyAidl` is being constructed, before `AServiceManager_addService`, so an abort here means the service never registers. That is exactly the observed symptom: the process dies, init restarts it because the rc has no `oneshot`, and system_server keeps retrying `android.hardware.sensors.ISensors/default`.

The exact "about 9 seconds" is not explained by any timeout in the source. The most consistent reading is boot timing: the HAL starts late in boot, and the first failed open or the first empty handshake reply aborts it immediately. Marked not verified: no Serapis guest log of this abort was available, and the shipped guest registers successfully in about 0.2 s (`kernel.log` line 2835 at 90.84 s, servicemanager at 91.03 s).

## 6. When the AIDL service registers (Q6)

Registration is unconditional in `main()`, but it only runs after the sub-HAL list has been constructed. The condition is therefore "the process reaches `AServiceManager_addService` and that call returns `STATUS_OK`".

| Step | Code | Failure mode |
|---|---|---|
| construct `HalProxyAidl` | `ndk::SharedRefBase::make<HalProxyAidl>()` in [service.cpp](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/service.cpp) | the sub-HAL constructor aborts (see Q5), so `main` never continues |
| build the sub-HAL list | `HalProxy` constructor loops `/vendor/etc/sensors/hals.conf` then `/odm/etc/sensors/hals.conf`, `dlopen`s each `.so` and calls `sensorsHalGetSubHal_2_1` | a missing file only logs `Failed to load subHal config file`; a failed `dlopen` only logs; neither is fatal |
| add the service | `AServiceManager_addService(halProxy->asBinder().get(), "android.hardware.sensors.ISensors/default")`, then `CHECK_EQ(status, STATUS_OK)` | a non-OK binder status calls `CHECK` and aborts |
| join the pool | `ABinderProcess_joinThreadPool()` | normal blocking |

Source for the loader: [`sensors/common/default/2.X/multihal/HalProxy.cpp`](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/common/default/2.X/multihal/HalProxy.cpp). Source for the AIDL name and fragment: [`android.hardware.sensors-multihal.xml`](https://android.googlesource.com/platform/hardware/interfaces/+/refs/heads/android15-release/sensors/aidl/multihal/android.hardware.sensors-multihal.xml), which declares `android.hardware.sensors` version 3, `ISensors/default`.

An empty or no-sensor implementation is possible. If `hals.conf` is missing, empty, or lists no loadable library, `mSubHalList` stays empty; the service still registers, and `getSensorsList` returns an empty vector. So the AIDL service can register with zero sensors. It cannot register if the configured sub-HAL aborts during construction, which is what the Cuttlefish `android.hardware.sensors@2.1-impl.cuttlefish.so` does when the transport is absent.

| Scenario | Service registers | Sensors |
|---|---|---|
| Cuttlefish sub-HAL present and host answers `list-sensors` | yes | the mask the host returns |
| Cuttlefish sub-HAL present, host absent or silent | no, the sub-HAL aborts | n/a |
| `hals.conf` empty or all libraries fail to load | yes | none |
| `hals.conf` replaced with a stub sub-HAL that returns an empty list | yes | none |

## 7. Implementation implications for Serapis

A Rust host service can replace the Cuttlefish one. The minimum is: create the right virtio-console ports before the guest HAL starts, read the 8-byte frames, answer `list-sensors`, and keep the channel drained.

### 7.1 Ports to create

The guest image decides the layout. The observed Serapis guest is Android 17, so use the two-channel layout.

| Channel | crosvm argument | Host side | Guest side |
|---|---|---|---|
| control | `--serial hardware=virtio-console,num=19,type=file,path=<control>.out,input=<control>.in` | write `<control>.in`, read `<control>.out` | `/dev/hvc18` |
| data | `--serial hardware=virtio-console,num=20,type=file,path=<data>.out,input=<data>.in` | write `<data>.in`, read `<data>.out` | `/dev/hvc19` |

If the guest is actually an AOSP 15 image, use one port: `num=14` gives `/dev/hvc13`, with a single `sensors_fifo_vm.in` and `.out` pair.

The ports must exist before `vendor.sensors-hal-multihal` starts. If the port is missing, the sub-HAL aborts on `open()`.

### 7.2 Framing and handshake

| Task | Detail |
|---|---|
| Read a frame | read 8 bytes, decode `command`, `is_response`, `payload_size` (little-endian), then read exactly `payload_size` bytes |
| Write a frame | write 8-byte header then payload; set `is_response=1` and `command=2` for replies |
| Answer `list-sensors` | reply with the decimal mask plus optional `\n`, for example `503\n` or `0\n` |
| Drain the rest | read and discard `time:`, `set-delay:`, and `set:` frames; they need no reply |
| Stream data | on the data channel, write `<name>:<x>:<y>:<z>\n` or `<name>:<value>\n` at the interval requested by `set-delay` |
| Watch for activation | the host should only stream after it has seen `list-sensors` |

### 7.3 Minimal valid reply set

| Requirement | Minimum |
|---|---|
| Make the HAL register | answer `list-sensors` with a parseable mask; `0` is valid and yields zero sensors |
| Keep the HAL alive | keep both ends open and keep reading; a closed or full channel turns the next guest `Send` into a fatal abort |
| Provide sensors | return a non-zero mask and stream the matching named lines; the phone default is mask `0x1f7` (accelerometer, gyroscope, magnetic, temperature, proximity, light, pressure, humidity) |

If Serapis only needs `sys.boot_completed`, the smallest safe host replies `list-sensors` with `0`, drains the control channel, and does nothing on the data channel. The service registers with zero sensors, and sensor dependent CTS tests will fail.

If Serapis instead removes the host entirely, it must also remove or stub the sub-HAL: install an empty `/vendor/etc/sensors/hals.conf`, or a stub sub-HAL that returns an empty sensor list. Otherwise the Cuttlefish sub-HAL aborts on `open()` and the AIDL service never registers.

## 8. Runtime evidence collected from the test host

These are read-only observations from `serapis-vm`. They are not web sources, so they are cited by absolute path.

| Artifact | What it shows |
|---|---|
| `/home/serapis/serapis/run/cf-crosvm-argv.txt` | the full shipped crosvm argv, including `num=19` control and `num=20` data |
| `/home/serapis/cf/cuttlefish_runtime/logs/launcher.log` | `-sensors_fd=145` in the WebRTC block, and the `sensors_simulator` control and data fd arguments |
| `/home/serapis/cf/cuttlefish_runtime/logs/kernel.log` | init parsed the sensors rc, started `vendor.sensors-hal-multihal` |
| `/home/serapis/cf/cuttlefish_runtime/logs/logcat` | the fingerprint (`:17/`) and the healthy sensors registration |
| `/home/serapis/serapis/run/m0-boot/stage/system/build.prop` | the Serapis guest is Android 17, SDK 37 |
| `strings /home/serapis/cf/super.img` | `/dev/hvc18`, `/dev/hvc19`, and `android.hardware.sensors@2.1-impl.cuttlefish.so` |

## 9. Not verified

| Item | Status |
|---|---|
| The exact source of the Android 17 two-channel guest sub-HAL (`/dev/hvc18` and `/dev/hvc19` open calls) | not verified in AOSP source; inferred from the host comment in `crosvm_manager.cpp` and from the guest image strings |
| The exact cause and timing of the reported 9 second SIGABRT | measured on 2026-12-02: the abort is 2.3 s after start (`sig=6` at 57.5 s, service start at 55.2 s). The source has no timer, so it is startup work, not a timeout |
| Whether `-sensors_fd_in` and `-sensors_fd_out` ever existed | not verified as real flags; searches return zero results, so they are treated as a misnaming of `--sensors_in_fd` and `--sensors_out_fd` |
| The AOSP 15 WebRTC host formatter for the guest data lines | not fully verified; the guest parser in `multihal_sensors_qemu.cpp` is the definitive contract, and the newer `sensors_hal_proxy.cpp` matches it |
| Whether the Serapis guest ships the AOSP 15 single-channel or the Android 17 two-channel sub-HAL | verified on 2026-12-02: the guest writes `list-sensors` to `/dev/hvc18`. A probe routed all twenty ports to files, and `port19.out` held the 20 byte frame. The AOSP `main` `shared/sensors/multihal/entry.cpp` single-channel `/dev/hvc13` is not the code this image runs |
