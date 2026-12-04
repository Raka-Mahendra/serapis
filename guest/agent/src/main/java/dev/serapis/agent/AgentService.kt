package dev.serapis.agent

import android.app.Service
import android.content.Intent
import android.os.IBinder
import android.util.Log
import java.io.File
import kotlin.concurrent.thread

/** Opens the two channels when the system starts the service. */
class AgentService : Service() {
    override fun onCreate() {
        super.onCreate()
        val hvc3 = File("/dev/hvc3")
        val hvc4 = File("/dev/hvc4")
        makeRaw(hvc3)
        makeRaw(hvc4)
        thread(name = "serapis-hvc3", isDaemon = true) {
            HvcServer(hvc3).run()
        }
        thread(name = "serapis-hvc4", isDaemon = true) {
            EventWriter(hvc4).run()
        }
    }

    /**
     * A virtio-console port appears as a tty, and a tty echoes input by default. The frame
     * protocol on hvc3 is byte-exact, so the echo has to go before anything reads the port.
     * There is no Java termios call, so `stty` is run with the device as its stdin.
     */
    private fun makeRaw(device: File) {
        try {
            val process = ProcessBuilder("/system/bin/stty", "raw", "-echo", "-icanon")
                .redirectInput(device)
                .redirectErrorStream(true)
                .start()
            process.inputStream.readBytes()
            process.waitFor()
        } catch (error: Exception) {
            Log.e(TAG, "stty failed for ${device.absolutePath}", error)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int = START_STICKY

    override fun onBind(intent: Intent?): IBinder? = null

    private companion object {
        const val TAG = "SerapisAgent"
    }
}
