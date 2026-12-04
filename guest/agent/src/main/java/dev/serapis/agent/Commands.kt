package dev.serapis.agent

import android.content.Context
import android.util.Base64
import java.io.File
import java.io.FileOutputStream
import java.io.OutputStream
import org.json.JSONObject

/** M1 serves the status, launch, screenshot and install methods. */
class Commands(private val context: Context) {
    private var upload: File? = null
    private var uploadOut: OutputStream? = null

    fun dispatch(payload: ByteArray): ByteArray {
        val request = try {
            Json.parse(payload)
        } catch (error: Exception) {
            return Json.error(0, "invalid request: ${error.message}")
        }

        return try {
            when (request.method) {
                "get_status" -> Json.result(
                    request.id,
                    JSONObject()
                        .put("boot_state", "ready")
                        .put("agent_version", "0.1.0")
                        .toString(),
                )
                "launch_app" -> launch(request)
                "get_screenshot" -> screenshot(request)
                "install_package" -> install(request)
                else -> Json.error(request.id, "unknown method: ${request.method}")
            }
        } catch (error: Exception) {
            Json.error(request.id, error.message ?: "command failed")
        }
    }

    private fun launch(request: Json.Request): ByteArray {
        val packageName = request.params.optString("package")
        if (packageName.isEmpty()) {
            return Json.error(request.id, "package is required")
        }
        Shell.launch(context, packageName)
        return Json.result(request.id, "ok")
    }

    private fun screenshot(request: Json.Request): ByteArray {
        val png = Shell.screenshot()
        // `result` is a JSON string, so the PNG travels base64-encoded.
        return Json.result(request.id, Base64.encodeToString(png, Base64.NO_WRAP))
    }

    /**
     * Uploads one APK in pieces: `begin` opens a file, `chunk` appends base64 bytes, and `commit`
     * installs it. The frame limit is 1 MiB, so the caller sends chunks.
     */
    private fun install(request: Json.Request): ByteArray {
        return when (request.params.optString("mode")) {
            "begin" -> {
                val name = request.params.optString("name", "upload.apk")
                uploadOut?.close()
                upload?.delete()
                val file = File(context.cacheDir, name)
                upload = file
                uploadOut = FileOutputStream(file)
                Json.result(request.id, "started")
            }
            "chunk" -> {
                val out = uploadOut ?: return Json.error(request.id, "no upload in progress")
                val data = request.params.optString("data")
                out.write(Base64.decode(data, Base64.DEFAULT))
                Json.result(request.id, "ok")
            }
            "commit" -> {
                val file = upload ?: return Json.error(request.id, "no upload in progress")
                uploadOut?.close()
                uploadOut = null
                upload = null
                try {
                    val output = Shell.exec("pm", "install", "-r", file.absolutePath)
                    Json.result(
                        request.id,
                        JSONObject()
                            .put("success", true)
                            .put("output", output.trim())
                            .toString(),
                    )
                } finally {
                    file.delete()
                }
            }
            else -> Json.error(request.id, "unknown install mode")
        }
    }
}