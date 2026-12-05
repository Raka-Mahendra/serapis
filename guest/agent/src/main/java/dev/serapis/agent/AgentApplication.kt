package dev.serapis.agent

import android.app.Application
import android.content.Intent

/**
 * A persistent system app: the platform starts the process at boot, so the service is started
 * from here. Without this (and the boot receiver) nothing opens the `hvc` channels, and the
 * supervisor's handshake waits forever on a normal boot.
 */
class AgentApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        startService(Intent(this, AgentService::class.java))
    }
}
