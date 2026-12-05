package dev.serapis.agent

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

/**
 * Starts the agent on boot. Only the two boot actions are acted on, so an explicit broadcast with
 * another action cannot make a system-uid service start.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_LOCKED_BOOT_COMPLETED ->
                context.startService(Intent(context, AgentService::class.java))

            else -> Log.w(TAG, "ignoring unexpected action ${intent.action}")
        }
    }

    private companion object {
        const val TAG = "SerapisAgent"
    }
}
