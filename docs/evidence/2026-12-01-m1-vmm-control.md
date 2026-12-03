# M1: crosvm control on a live VM

| Item | Value |
|---|---|
| date | 2026-12-03 |
| OS / version | Ubuntu, Linux 6.8.0-151-generic x86_64, inside VirtualBox 7.2.22r175245 |
| CPU / RAM / GPU | Intel Core i5-8350U, 4 vCPU / 3.8 GiB, no GPU |
| driver version | `n/a` |
| crosvm commit | `80376d9` |
| image build ID | M0 `run/m0` direct kernel boot (`kernel`, `initramfs.img`, `super.img`) |

## 1. Host and guest

| Item | Value |
|---|---|
| host `HypervisorPresent` | `False`; Hyper-V is off, so VirtualBox keeps VT-x |
| VirtualBox nested VT-x | `nested-hw-virt=on` |
| guest `/dev/kvm` | `crw-rw---- root kvm`; open `O_RDWR` succeeds |
| guest modules | `kvm_intel`, `kvm` |
| guest user | `serapis`, member of `kvm` |

The M0 Linux VM lost `/dev/kvm` when Hyper-V was enabled on the Windows host. With Hyper-V off
again, nested virtualisation works. WHPX and nested KVM cannot run at the same time on this
Windows 10 host.

## 2. Boot crosvm with a control socket

Command, reconstructed from the M0 `run/m0/argv.txt`:

```bash
cd ~/src/crosvm
mapfile -t argv < ~/serapis/run/m0/argv.txt
setsid nohup ./target/release/crosvm "${argv[@]}" \
    > ~/serapis/run/m0/crosvm-live.log 2>&1 < /dev/null &
```

Output: `socket ready: /home/serapis/serapis/run/m0/crosvm.sock` within 30 s.

## 3. Pause and resume through `libcrosvm_control.so`

Command:

```bash
cd ~/serapis-m1
export LIBRARY_PATH="$HOME/src/crosvm/target/release"
export LD_LIBRARY_PATH="$HOME/src/crosvm/target/release"
export SERAPIS_CROSVM_SOCKET="$HOME/serapis/run/m0/crosvm.sock"
~/.cargo/bin/cargo test -p serapis-vmm-control \
    --features crosvm-control --test real_vm -- --ignored
```

Output:

```text
running 1 test
test pause_and_resume_answer_on_a_live_vm ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## 4. Stop

Command:

```bash
python3 ~/serapis/tools/m0/crosvm_control_probe.py \
    --lib ~/src/crosvm/target/release/libcrosvm_control.so \
    --socket ~/serapis/run/m0/crosvm.sock \
    --call crosvm_client_stop_vm
```

Output: `crosvm_client_stop_vm(...) -> True`, and `pgrep -x crosvm` finds nothing afterwards.

## 5. What it proves and what it does not

| Claim | Status |
|---|---|
| `crosvm_client_suspend_vm` and `crosvm_client_resume_vm` return success through the Rust wrapper | proven |
| `CrosvmControl::new(socket_path)` works with the supervisor's socket path | proven |
| the guest vCPUs actually stop and resume | not measured here; M0 Task 7 measured log growth stopping and resuming |
| `crosvm_client_balloon_vms` | not called against a VM yet |
