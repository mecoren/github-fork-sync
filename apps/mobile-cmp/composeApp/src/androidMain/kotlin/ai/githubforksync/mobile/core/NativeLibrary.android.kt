package ai.githubforksync.mobile.core

import ai.githubforksync.mobile.AndroidBootstrap
import ai.githubforksync.mobile.platform.AndroidPlatformContext
import android.content.Context
import java.io.File

/** Android 侧 JNI 平台初始化入口（当前用于 rustls 系统证书校验器注入 Context）。 */
internal object AndroidNativeBridge {
    external fun nativeInitAndroid(context: Context)
}

internal actual fun loadNativeLibrary() {
    System.loadLibrary("gfs_jni")
    AndroidPlatformContext.application?.let { AndroidNativeBridge.nativeInitAndroid(it) }
}

internal actual fun defaultBridgeConfig(): BridgeConfig {
    val context = AndroidPlatformContext.application
        ?: return BridgeConfig(fixture = true, viewportWidth = 390.0)
    val root = File(context.filesDir, "github-fork-sync").apply { mkdirs() }
    val key = SecureVaultKey.loadOrCreate(context)
    return BridgeConfig(
        settingsPath = File(root, "settings.json").absolutePath,
        vaultPath = File(root, "tokens.dat").absolutePath,
        logDir = File(root, "logs").absolutePath,
        vaultKey = key.map { it.toInt() and 0xFF },
        page = AndroidBootstrap.page,
        theme = AndroidBootstrap.theme,
        fixture = AndroidBootstrap.fixture,
        viewportWidth = 390.0,
    )
}
