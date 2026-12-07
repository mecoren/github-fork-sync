package ai.githubforksync.compose.core

/** JNI 动态库的薄封装；具体导出在 `gfs-jni`。 */
internal expect class NativeCore() {
    fun create(configJson: String): Long
    fun destroy(handle: Long)
    fun meta(handle: Long): String
    fun rows(handle: Long): String
    fun tableRevision(handle: Long): Long
    fun pump(handle: Long): Boolean
    fun effects(handle: Long): String
    fun scrollTarget(handle: Long): Long
    fun windowBounds(handle: Long): String?
    fun command(handle: Long, commandJson: String): String?
    fun appConfig(): String
    fun appVersion(): String
}

internal expect fun loadNativeLibrary()

/** 平台默认启动配置；桌面端主要使用 `Main.kt` 解析命令行后的配置。 */
internal expect fun defaultBridgeConfig(): BridgeConfig
