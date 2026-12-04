package dev.serapis.agent

import java.io.File

import android.content.Context
import android.content.Intent

/** The small set of guest actions M1 needs. */
object Shell {
    fun exec(vararg command: String): String {
        val process = ProcessBuilder(*command).redirectErrorStream(true).start()
        val output = process.inputStream.use { it.readBytes().toString(Charsets.UTF_8) }
        val code = process.waitFor()
        check(code == 0) { "${command.joinToString(" ")} exited $code: ${output.trim()}" }
        return output
    }

    /**
     * Launches the package's default activity through the framework. `monkey` runs as the app uid
     * and is killed (exit 137), while `getLaunchIntentForPackage` + `startActivity` runs in-process
     * with the agent's own identity.
     */
    fun launch(context: Context, packageName: String) {
        val intent = context.packageManager.getLaunchIntentForPackage(packageName)
            ?: error("$packageName has no launcher activity")
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)
    }

    /** PNG bytes of the current screen. `screencap` needs a system app, which this is. */
    fun screenshot(): ByteArray {
        val file = File.createTempFile("serapis-shot", ".png")
        try {
            exec("screencap", "-p", file.absolutePath)
            return file.readBytes()
        } finally {
            file.delete()
        }
    }
}