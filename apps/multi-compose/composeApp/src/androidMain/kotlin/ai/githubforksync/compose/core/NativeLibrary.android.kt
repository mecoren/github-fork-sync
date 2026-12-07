package ai.githubforksync.compose.core

import ai.githubforksync.compose.AndroidBootstrap
import ai.githubforksync.compose.platform.AndroidPlatformContext
import java.io.File

internal actual fun loadNativeLibrary() {
    System.loadLibrary("gfs_jni")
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
