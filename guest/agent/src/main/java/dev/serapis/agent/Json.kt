package dev.serapis.agent

import org.json.JSONObject

/**
 * The RPC envelope, matching `serapis-agent-protocol::rpc`.
 *
 * A request carries `id`, `method`, `params` (a JSON string, not an object), and `deadline_ms`.
 * A response echoes `id` and `ok`, then holds either `result` or `error`. `org.json` ships with
 * Android, so no JSON dependency is added.
 */
object Json {
    data class Request(
        val id: Long,
        val method: String,
        val params: JSONObject,
        val deadlineMs: Long,
    )

    fun parse(payload: ByteArray): Request {
        val root = JSONObject(String(payload, Charsets.UTF_8))
        val rawParams = root.optString("params")
        return Request(
            id = root.getLong("id"),
            method = root.getString("method"),
            params = if (rawParams.isEmpty()) JSONObject() else JSONObject(rawParams),
            deadlineMs = root.optLong("deadline_ms"),
        )
    }

    fun result(id: Long, value: String): ByteArray = JSONObject()
        .put("id", id)
        .put("ok", true)
        .put("result", value)
        .toString()
        .toByteArray(Charsets.UTF_8)

    fun error(id: Long, message: String): ByteArray = JSONObject()
        .put("id", id)
        .put("ok", false)
        .put("error", message)
        .toString()
        .toByteArray(Charsets.UTF_8)
}