# M1: supervisor process and console transport

| Item | Value |
|---|---|
| date | 2026-12-03 |
| OS / version | Ubuntu, Linux 6.8.0-151-generic x86_64, inside VirtualBox 7.2.22r175245 |
| CPU / RAM / GPU | Intel Core i5-8350U, 4 vCPU / 3.8 GiB, no GPU |
| driver version | `n/a` |
| crosvm commit | `80376d9` |
| image build ID | M0 `run/m0` (`kernel`, `initramfs.img`, `super.img`) |

## 1. The transport

| Port | Host side |
|---|---|
| `hvc0`-`hvc2` | `type=file`, one-way logs |
| `hvc3` | `type=unix-stream,path=hvc3.sock,input-unix-stream`, two-way RPC |
| `hvc4` | `type=unix-stream,path=hvc4.sock`, one-way events |

crosvm is the client: it connects to a socket that the host already bound. Measured
directly: with no listener, crosvm exits with `Failed to connect to socket: No such file or
directory (os error 2)`.

## 2. Command

```bash
cd ~/serapis-m1
~/.cargo/bin/cargo build -p serapis-supervisor --bin serapis-supervisor
./target/debug/serapis-supervisor \
    --crosvm ~/src/crosvm/target/release/crosvm \
    --root ~/serapis/run/m1-supervisor \
    --kernel ~/serapis/run/m0/kernel \
    --initrd ~/serapis/run/m0/initramfs.img \
    --disk ~/serapis/run/m0/super.img \
    --mem 2048
```

The binary binds `hvc3.sock` and `hvc4.sock`, spawns crosvm, accepts both sockets, and calls
`run`.

## 3. Output

```text
crosvm pid 4371
[... INFO crosvm::crosvm::sys::linux] crosvm entering multiprocess mode
[... INFO device_virtio_block] Trying to attach block device: .../super.img
[... INFO disk] disk size 8589934592
[... INFO x86_64] Loaded bzImage kernel
serapis-supervisor: no handshake reply after 3 attempts
EXIT=1
no-crosvm
```

## 4. What it proves and what it does not

| Claim | Status |
|---|---|
| the binary builds the argv, spawns crosvm, and crosvm loads the kernel | proven |
| the host binds `hvc3`/`hvc4` and crosvm connects to both | proven; a failed connect reports `crosvm did not connect` |
| the handshake writes the token three times and gives up after 6 s | proven |
| the binary exits `1`, kills crosvm, and leaves no process | proven |
| the guest agent echoes the token and sends `boot_completed` | not proven; the agent is Task 7 |
| heartbeats keep the watchdog quiet, and doze shuts down | not proven live; the driver is unit-tested with a paused clock |

## 5. A FIFO pair was rejected

The first version used `type=file,path=hvc3.out,input=hvc3.in` with a FIFO pair. The handshake
failed as expected, but the process then hung: a cancelled `tokio::fs` read leaves a blocking
task, and the runtime waits for it on shutdown. `timeout 40` had to kill it (`exit=124`). The
Unix stream socket is async and closes cleanly, so it replaced the FIFO pair.

## 6. History

| Date | Change |
|---|---|
| 2026-12-03 | First run. crosvm connects to host-bound Unix sockets, the handshake times out as expected without the agent, and the process exits cleanly |
