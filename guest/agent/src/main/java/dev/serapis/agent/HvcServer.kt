package dev.serapis.agent

import android.util.Log
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File

private const val MAX_FRAME = 1024 * 1024
private const val KIND_RPC_REQUEST = 1
private const val KIND_RPC_RESPONSE = 2
private const val KIND_EVENT = 3
private const val TAG = "SerapisAgent"

/**
 * Serves the `hvc3` channel.
 *
 * The framing matches `serapis-agent-protocol`: a little-endian `u32` length that covers the kind
 * byte and the payload, then the kind byte, then the payload. Java reads big-endian, so every
 * length goes through [Integer.reverseBytes].
 *
 * A [KIND_EVENT] frame is the handshake: the host sends an 8-byte token and expects the same
 * bytes back. Any other frame is a [KIND_RPC_REQUEST] and its reply is a [KIND_RPC_RESPONSE].
 */
class HvcServer(private val device: File, private val commands: Commands) {
    fun run() {
        Log.i(TAG, "opening ${device.absolutePath}")
        DataInputStream(device.inputStream().buffered()).use { input ->
            DataOutputStream(device.outputStream().buffered()).use { output ->
                while (true) {
                    val length = try {
                        Integer.reverseBytes(input.readInt())
                    } catch (_: Exception) {
                        Log.i(TAG, "channel closed")
                        return
                    }
                    if (length !in 1..MAX_FRAME) {
                        Log.e(TAG, "invalid frame length: $length")
                        return
                    }
                    val kind = input.readUnsignedByte()
                    val payload = ByteArray(length - 1).also { input.readFully(it) }
                    handle(output, kind, payload)
                }
            }
        }
    }

    private fun handle(output: DataOutputStream, kind: Int, payload: ByteArray) {
        when (kind) {
            KIND_EVENT -> writeFrame(output, KIND_EVENT, payload)
            KIND_RPC_REQUEST -> {
                val reply = commands.dispatch(payload)
                if (reply != null) {
                    writeFrame(output, KIND_RPC_RESPONSE, reply)
                }
            }
            else -> Log.w(TAG, "ignoring frame kind $kind")
        }
    }

    private fun writeFrame(output: DataOutputStream, kind: Int, payload: ByteArray) {
        output.writeInt(Integer.reverseBytes(payload.size + 1))
        output.writeByte(kind)
        output.write(payload)
        output.flush()
    }
}