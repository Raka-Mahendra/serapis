package dev.serapis.agent

import android.app.Service
import android.content.Intent
import android.os.IBinder
import java.io.File
import kotlin.concurrent.thread

/** Opens the two channels when the system starts the service. */
class AgentService : Service() {
    override fun onCreate() {
        super.onCreate()
        thread(name = "serapis-hvc3", isDaemon = true) {
            HvcServer(File("/dev/hvc3")).run()
        }
        thread(name = "serapis-hvc4", isDaemon = true) {
            EventWriter(File("/dev/hvc4")).run()
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int = START_STICKY

    override fun onBind(intent: Intent?): IBinder? = null
}