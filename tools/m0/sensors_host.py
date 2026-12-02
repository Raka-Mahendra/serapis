#!/usr/bin/env python3
"""Minimal Cuttlefish sensors host responder for the Serapis direct boot.

The guest sub-HAL ``android.hardware.sensors@2.1-impl.cuttlefish`` opens
``/dev/hvc18`` (control) and ``/dev/hvc19`` (data) and aborts with SIGABRT
unless the control channel answers ``list-sensors``. crosvm routes those two
ports to a pair of FIFOs per channel (``path`` is guest to host, ``input`` is
host to guest), so a host process has to read the guest frames and reply.

This responder answers ``list-sensors`` with a zero mask, which is a valid
reply, registers the AIDL service with no sensors, and drains every other
frame. It is enough to let ``system_server`` stop retrying
``android.hardware.sensors.ISensors/default`` and reach
``sys.boot_completed``. It is M0 tooling; the product service is a design
decision recorded separately.

Frame format, from ``common/libs/transport/channel.h``: an 8 byte header of
``uint32_t command:31``, ``bool is_response:1``, ``uint32_t payload_size``,
little endian, then ``payload_size`` payload bytes.

Usage: sensors_host.py CONTROL_OUT CONTROL_IN DATA_OUT DATA_IN
"""

from __future__ import annotations

import os
import struct
import sys
import threading

HEADER = 8
REPLY_COMMAND = 2  # kUpdateHal, ignored by the guest
# The guest only sends short ASCII commands (list-sensors, time:, set-delay:,
# set:). A payload size above this is a malformed or hostile frame, and trusting
# it would make the responder allocate and read up to 4 GiB.
MAX_PAYLOAD = 64 * 1024


def log(message: str) -> None:
    print(message, file=sys.stderr, flush=True)


def open_channel(path: str) -> int:
    # Every FIFO end has to be open before crosvm starts. A blocking O_RDONLY
    # open would deadlock against crosvm's blocking write open, and an
    # O_RDONLY|O_NONBLOCK read end sees EOF immediately while no writer exists,
    # which would make the responder exit before crosvm arrives. O_RDWR returns
    # at once and keeps both ends alive. The responder is a supervised child of
    # the boot script, which kills it when crosvm exits, so EOF is not the stop
    # signal; an interrupted script is covered by its EXIT trap.
    return os.open(path, os.O_RDWR)


def read_exact(fd: int, count: int) -> bytes | None:
    buffer = bytearray()
    while len(buffer) < count:
        chunk = os.read(fd, count - len(buffer))
        if not chunk:
            return None
        buffer.extend(chunk)
    return bytes(buffer)


def read_frame(fd: int) -> tuple[int, bool, bytes] | None:
    header = read_exact(fd, HEADER)
    if header is None:
        return None
    word0, size = struct.unpack("<II", header)
    if size > MAX_PAYLOAD:
        log(f"frame payload {size} exceeds {MAX_PAYLOAD}; closing the channel")
        return None
    payload = b"" if size == 0 else read_exact(fd, size)
    if payload is None:
        return None
    return word0 & 0x7FFFFFFF, bool(word0 >> 31), payload


def write_frame(fd: int, command: int, is_response: bool, payload: bytes) -> None:
    word0 = (command & 0x7FFFFFFF) | ((1 if is_response else 0) << 31)
    frame = struct.pack("<II", word0, len(payload)) + payload
    # A FIFO write can be short when the pipe buffer is nearly full, so keep
    # writing until the whole frame is out.
    view = memoryview(frame)
    while view:
        written = os.write(fd, view)
        view = view[written:]


def serve_control(source: int, sink: int) -> None:
    log("control loop: guest frames from path, replies to input")
    try:
        while True:
            frame = read_frame(source)
            if frame is None:
                log("control channel closed")
                return
            command, is_response, payload = frame
            log(f"control frame command={command} response={is_response} payload={payload!r}")
            if payload.rstrip(b"\0\n") == b"list-sensors":
                # A zero mask is a valid reply: the service registers with no
                # sensors. The trailing newline matches the Cuttlefish host.
                write_frame(sink, REPLY_COMMAND, True, b"0\n")
                log("answered list-sensors with mask 0")
    finally:
        os.close(source)
        os.close(sink)


def drain_data(source: int) -> None:
    log("data loop: draining guest frames")
    try:
        while read_frame(source) is not None:
            pass
    finally:
        os.close(source)
    log("data channel closed")


def main() -> int:
    if len(sys.argv) != 5:
        log(__doc__ or "usage: sensors_host.py CONTROL_OUT CONTROL_IN DATA_OUT DATA_IN")
        return 2
    control_out, control_in, data_out, data_in = sys.argv[1:5]
    # crosvm opens path= for writing and input= for reading, and a FIFO open
    # blocks until the other end exists. Every end has to be open before the VM
    # starts, so all four are opened here; open_channel explains why O_RDWR.
    control_source = open_channel(control_out)
    control_sink = open_channel(control_in)
    data_source = open_channel(data_out)
    _data_sink = open_channel(data_in)
    log("all four sensors FIFO ends are open")
    threading.Thread(target=drain_data, args=(data_source,), daemon=True).start()
    serve_control(control_source, control_sink)
    return 0


if __name__ == "__main__":
    sys.exit(main())
