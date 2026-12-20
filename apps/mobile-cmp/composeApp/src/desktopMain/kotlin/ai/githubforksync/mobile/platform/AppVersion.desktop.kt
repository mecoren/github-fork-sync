package ai.githubforksync.mobile.platform

import java.io.File

internal actual fun platformAppVersion(fallback: String): String {
    val start = File(System.getProperty("user.dir").orEmpty().ifEmpty { "." }).absoluteFile
    generateSequence(start) { it.parentFile }.take(8).forEach { dir ->
        val file = File(dir, "version.properties")
        if (file.isFile) {
            val name = file.useLines { lines ->
                lines.firstOrNull { it.startsWith("VERSION_NAME=") }
                    ?.substringAfter("=")
                    ?.trim()
            }
            if (!name.isNullOrEmpty()) return name
        }
    }
    return fallback
}
