package dev.serapis.agent

import android.content.Context
import android.util.Base64
import org.json.JSONObject

/** M1 serves three methods. The rest of `control-api.md` §2 arrives when a task needs it. */
class Commands(private val context: Context) {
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
}