package dev.serapis.agent

import java.io.DataOutputStream

/** The frame kinds and writer shared by the `hvc3` server and the `hvc4` event writer. */
object Frames {
    /** The hard frame limit, matching `serapis-agent-protocol::MAX_FRAME_BYTES`. */
    const val MAX_FRAME = 1024 * 1024

    const val RPC_REQUEST = 1
    const val RPC_RESPONSE = 2
    const val EVENT = 3
    const val HEARTBEAT = 5

    /**
     * Writes one frame: a little-endian `u32` length that covers the kind byte and the payload,
     * then the kind, then the payload. Java writes big-endian, so the length is byte-reversed.
     *
     * Returns `false` when the frame would exceed [MAX_FRAME]; the caller must report that as an
     * error instead of writing a length the host will reject and desync on.
     */
    fun write(output: DataOutputStream, kind: Int, payload: ByteArray): Boolean {
        val length = payload.size + 1
        if (length > MAX_FRAME) {
            return false
        }
        output.writeInt(Integer.reverseBytes(length))
        output.writeByte(kind)
        output.write(payload)
        output.flush()
        return true
    }
}
