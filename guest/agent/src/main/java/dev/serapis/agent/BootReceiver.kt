package dev.serapis.agent

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Starts the agent on boot. The action is the protected `BOOT_COMPLETED` broadcast, so only the
 * system can send it; it is a fallback for a persistent start that did not happen.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        context.startService(Intent(context, AgentService::class.java))
    }
}
