package com.progresstown.idea

import java.net.URI
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse
import java.time.Duration

/**
 * Zero-dependency async HTTP client for Progress Town desktop app (127.0.0.1:47821).
 */
object ProgressTownClient {
    private val port: Int = System.getProperty("progressTown.port")?.toIntOrNull() ?: 47821

    private val client: HttpClient = HttpClient.newBuilder()
        .connectTimeout(Duration.ofMillis(1200))
        .build()

    fun postTask(
        id: String,
        category: String,
        project: String?,
        title: String,
        status: String,
        progress: Double? = null,
        detail: String? = null,
        startedAt: Long? = null,
    ) {
        val sb = StringBuilder(256)
        sb.append('{')
        sb.append("\"id\":\"").append(escapeJson(id)).append('"')
        sb.append(",\"category\":\"").append(escapeJson(category)).append('"')
        sb.append(",\"sourceApp\":\"IntelliJ IDEA\"")
        if (!project.isNullOrBlank()) {
            sb.append(",\"project\":\"").append(escapeJson(project)).append('"')
        }
        sb.append(",\"title\":\"").append(escapeJson(title)).append('"')
        if (!detail.isNullOrBlank()) {
            sb.append(",\"detail\":\"").append(escapeJson(detail.take(80))).append('"')
        }
        sb.append(",\"status\":\"").append(escapeJson(status)).append('"')
        if (progress != null) {
            sb.append(",\"progress\":").append(String.format("%.1f", progress.coerceIn(0.0, 100.0)))
        } else {
            sb.append(",\"progress\":null")
        }
        if (startedAt != null) {
            sb.append(",\"startedAt\":").append(startedAt)
        }
        sb.append('}')
        postAsync("/api/task", sb.toString())
    }

    fun sendHeartbeat(project: String?) {
        val body = if (!project.isNullOrBlank()) {
            "{\"sourceApp\":\"IntelliJ IDEA\",\"project\":\"${escapeJson(project)}\"}"
        } else {
            "{\"sourceApp\":\"IntelliJ IDEA\"}"
        }
        postAsync("/api/heartbeat", body)
    }

    private fun postAsync(path: String, jsonBody: String) {
        try {
            val req = HttpRequest.newBuilder()
                .uri(URI.create("http://127.0.0.1:$port$path"))
                .timeout(Duration.ofMillis(1500))
                .header("Content-Type", "application/json; charset=utf-8")
                .POST(HttpRequest.BodyPublishers.ofString(jsonBody))
                .build()
            client.sendAsync(req, HttpResponse.BodyHandlers.discarding())
                .exceptionally { null }
        } catch (_: Throwable) {
            // Desktop app might not be running; fail silently
        }
    }

    private fun escapeJson(s: String): String {
        val out = StringBuilder(s.length + 8)
        for (ch in s) {
            when (ch) {
                '\\' -> out.append("\\\\")
                '"' -> out.append("\\\"")
                '\n' -> out.append("\\n")
                '\r' -> out.append("\\r")
                '\t' -> out.append("\\t")
                else -> if (ch.code < 0x20) out.append(' ') else out.append(ch)
            }
        }
        return out.toString()
    }
}
