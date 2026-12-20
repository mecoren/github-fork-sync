pluginManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        // rustls-platform-verifier 的 Android Kotlin 组件随 Cargo 缓存发布，
        // 版本必须与 Cargo.lock 中 rustls-platform-verifier-android 保持一致。
        val rustlsManifest = rootDir.resolve("../../crates/gfs-github/Cargo.toml").canonicalFile
        val rustlsMetadata = providers.exec {
            commandLine(
                "cargo",
                "metadata",
                "--format-version",
                "1",
                "--filter-platform",
                "aarch64-linux-android",
                "--manifest-path",
                rustlsManifest.absolutePath,
            )
        }.standardOutput.asText.get()
        val marker = "\"name\":\"rustls-platform-verifier-android\",\"version\":\""
        val markerIndex = rustlsMetadata.indexOf(marker)
        check(markerIndex >= 0) {
            "cargo metadata 中找不到 rustls-platform-verifier-android；请先执行 cargo fetch"
        }
        val manifestKey = "\"manifest_path\":\""
        val manifestStart = rustlsMetadata.indexOf(manifestKey, markerIndex)
        check(manifestStart >= 0) { "cargo metadata 缺少 rustls-platform-verifier-android 的 manifest_path" }
        val pathStart = manifestStart + manifestKey.length
        val pathEnd = rustlsMetadata.indexOf('"', pathStart)
        val verifierManifest = rustlsMetadata.substring(pathStart, pathEnd)
            .replace("\\\\", "\\")
            .replace("\\/", "/")
        val verifierRepo = java.io.File(java.io.File(verifierManifest).parentFile, "maven")
        check(verifierRepo.isDirectory) {
            "找不到 rustls-platform-verifier 本地 Maven 仓库：$verifierRepo"
        }
        maven {
            url = verifierRepo.toURI()
        }
    }
}

rootProject.name = "github-fork-sync-mobile-cmp"
include(":composeApp")
