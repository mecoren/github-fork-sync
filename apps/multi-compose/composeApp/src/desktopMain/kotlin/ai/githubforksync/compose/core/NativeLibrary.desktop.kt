package ai.githubforksync.compose.core

import java.io.File

internal actual fun loadNativeLibrary() {
    val fileName = if (System.getProperty("os.name").lowercase().contains("win")) {
        "gfs_jni.dll"
    } else {
        "libgfs_jni.so"
    }

    // 先走标准 java.library.path（Gradle run 已注入 target/debug）。
    try {
        System.loadLibrary("gfs_jni")
        return
    } catch (_: UnsatisfiedLinkError) {
        // 打包运行/IDE 运行时回退到仓库 target 目录。
    }

    val packaged = System.getProperty("compose.application.resources.dir")?.let { dir ->
        listOf(File(dir, fileName), File(dir, "windows/$fileName")).firstOrNull { it.isFile }
    }
    val appDir = System.getProperty("jpackage.app-path")
        ?.let { File(File(it).parentFile, fileName) }

    val fromLibraryPath = System.getProperty("java.library.path")
        .orEmpty()
        .split(File.pathSeparator)
        .filter { it.isNotBlank() }
        .map { File(it, fileName) }

    val fromRepoRoot = generateSequence(File(System.getProperty("user.dir")).absoluteFile) {
        it.parentFile
    }
        .take(8)
        .flatMap { root ->
            sequenceOf(
                File(root, "target/debug/$fileName"),
                File(root, "target/release/$fileName"),
            )
        }

    val candidate = (sequenceOf(packaged, appDir) + fromLibraryPath.asSequence() + fromRepoRoot)
        .filterNotNull()
        .firstOrNull { it.isFile }
    if (candidate != null) {
        System.load(candidate.absolutePath)
        return
    }

    throw UnsatisfiedLinkError(
        "找不到 $fileName；请先运行 cargo build -p gfs-jni，或把动态库放到 java.library.path",
    )
}

internal actual fun defaultBridgeConfig(): BridgeConfig = BridgeConfig()
