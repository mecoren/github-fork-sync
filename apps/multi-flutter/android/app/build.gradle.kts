plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "ai.githubforksync.github_fork_sync"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        // TODO: Specify your own unique Application ID (https://developer.android.com/studio/build/application-id.html).
        applicationId = "ai.githubforksync.github_fork_sync"
        // You can update the following values to match your application needs.
        // For more information, see: https://flutter.dev/to/review-gradle-config.
        // Rust 桥接库要求 API 24+（NDK 编译器包装器按 24 生成）。
        minSdk = maxOf(flutter.minSdkVersion, 24)
        targetSdk = flutter.targetSdkVersion
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    buildTypes {
        release {
            // TODO: Add your own signing config for the release build.
            // Signing with the debug keys for now, so `flutter run --release` works.
            signingConfig = signingConfigs.getByName("debug")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}

// ---- Rust 桥接库构建 ----
// 每次构建先把 crates/gfs-ffi 交叉编译成 jniLibs 下的三个 ABI，
// 这样 `flutter build apk` / `flutter run` 不需要手工准备 .so。
val mobileAppDir: File = rootProject.projectDir.parentFile
val isWindowsHost = System.getProperty("os.name").lowercase().contains("windows")
// `flutter build apk --target-platform android-arm64` 会传 target-platform，
// 据此只编译需要的 ABI；也可用 -Pgfs.abis=arm64-v8a 直接指定。
val flutterAbis = (project.findProperty("target-platform") as String?)
    ?.split(",")
    ?.mapNotNull {
        when (it.trim()) {
            "android-arm64" -> "arm64-v8a"
            "android-arm" -> "armeabi-v7a"
            "android-x64" -> "x86_64"
            else -> null
        }
    }
    ?.takeIf { it.isNotEmpty() }
    ?.joinToString(",")
val requestedAbis = (project.findProperty("gfs.abis") as String?)
    ?: flutterAbis
    ?: "arm64-v8a,x86_64"
val skipRustBuild = (project.findProperty("gfs.skipRust") as String?) == "true" ||
    System.getenv("GFS_SKIP_RUST_BUILD") == "1"

val buildRustLibs = tasks.register<Exec>("buildRustLibs") {
    workingDir = mobileAppDir
    if (isWindowsHost) {
        commandLine(
            listOf(
                "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass",
                "-File", "scripts/build-android-rust.ps1", "-Abis",
            ) + requestedAbis.split(","),
        )
    } else {
        commandLine(
            listOf("bash", "scripts/build-android-rust.sh", "-a") +
                requestedAbis.split(","),
        )
    }
    onlyIf { !skipRustBuild }
}

tasks.matching { it.name == "preBuild" }.configureEach {
    dependsOn(buildRustLibs)
}
