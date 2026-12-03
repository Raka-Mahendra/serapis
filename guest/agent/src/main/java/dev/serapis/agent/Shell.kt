package dev.serapis.agent

import java.io.File

/** The small set of guest shell actions M1 needs. */
object Shell {
    fun exec(vararg command: String): String {
        val process = ProcessBuilder(*command).redirectErrorStream(true).start()
        val output = process.inputStream.use { it.readBytes().toString(Charsets.UTF_8) }
        val code = process.waitFor()
        check(code == 0) { "${command.joinToString(" ")} exited $code: ${output.trim()}" }
        return output
    }

    /** Launches the package's default activity. `monkey` is simpler than guessing the activity. */
    fun launch(packageName: String): String =
        exec("monkey", "-p", packageName, "-c", "android.intent.category.LAUNCHER", "1")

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