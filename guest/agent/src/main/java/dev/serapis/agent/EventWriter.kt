package dev.serapis.agent

import android.util.Log
import java.io.DataOutputStream
import java.io.File

private const val KIND_EVENT = 3
private const val KIND_HEARTBEAT = 5
private const val TAG = "SerapisAgent"

/**
 * Writes the `hvc4` event channel: one `boot_completed` event, then a heartbeat every second.
 *
 * The supervisor waits for the event before it reports the guest ready, and uses the heartbeats
 * to keep its watchdog quiet. In M1 `boot_completed` means the agent is up, which is the
 * strongest claim the agent can make about the framework.
 */
class EventWriter(private val device: File) {
    fun run() {
        try {
            DataOutputStream(device.outputStream().buffered()).use { output ->
                Log.i(TAG, "opening ${device.absolutePath}")
                write(output, KIND_EVENT, "boot_completed".toByteArray(Charsets.UTF_8))
                while (true) {
                    Thread.sleep(1_000)
                    write(output, KIND_HEARTBEAT, ByteArray(0))
                }
            }
        } catch (error: Exception) {
            Log.e(TAG, "event channel stopped", error)
        }
    }

    private fun write(output: DataOutputStream, kind: Int, payload: ByteArray) {
        output.writeInt(Integer.reverseBytes(payload.size + 1))
        output.writeByte(kind)
        output.write(payload)
        output.flush()
    }
}