package ai.githubforksync.compose.core

internal actual class NativeCore actual constructor() {
    init {
        loadNativeLibrary()
    }

    actual fun create(configJson: String): Long = NativeBridge.nativeCreate(configJson)

    actual fun destroy(handle: Long) = NativeBridge.nativeDestroy(handle)

    actual fun meta(handle: Long): String = NativeBridge.nativeMeta(handle)

    actual fun rows(handle: Long): String = NativeBridge.nativeRows(handle)

    actual fun tableRevision(handle: Long): Long = NativeBridge.nativeTableRevision(handle)

    actual fun pump(handle: Long): Boolean = NativeBridge.nativePump(handle)

    actual fun effects(handle: Long): String = NativeBridge.nativeTakeEffects(handle)

    actual fun scrollTarget(handle: Long): Long = NativeBridge.nativeTakeScrollTarget(handle)

    actual fun windowBounds(handle: Long): String? = NativeBridge.nativeWindowBounds(handle)

    actual fun command(handle: Long, commandJson: String): String? =
        NativeBridge.nativeCommand(handle, commandJson)

    actual fun appConfig(): String = NativeBridge.nativeAppConfig()

    actual fun appVersion(): String = NativeBridge.nativeAppVersion()
}

/**
 * Kotlin `object` 的 native 方法在 JNI 层是实例方法，符号名不含签名后缀；
 * C 侧第二个参数为 `JObject`。
 */
private object NativeBridge {
    external fun nativeCreate(configJson: String): Long
    external fun nativeDestroy(handle: Long)
    external fun nativeMeta(handle: Long): String
    external fun nativeRows(handle: Long): String
    external fun nativeTableRevision(handle: Long): Long
    external fun nativePump(handle: Long): Boolean
    external fun nativeTakeEffects(handle: Long): String
    external fun nativeTakeScrollTarget(handle: Long): Long
    external fun nativeWindowBounds(handle: Long): String?
    external fun nativeCommand(handle: Long, commandJson: String): String?
    external fun nativeAppConfig(): String
    external fun nativeAppVersion(): String
}
