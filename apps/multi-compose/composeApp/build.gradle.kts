import org.jetbrains.compose.desktop.application.dsl.TargetFormat
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// AppImage 不需要 WiX，但 Compose 1.13 的 createDistributable 会校验该目录存在。
rootProject.layout.projectDirectory.dir("build/wix311").asFile.mkdirs()

plugins {
    alias(libs.plugins.kotlinMultiplatform)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
    alias(libs.plugins.kotlinSerialization)
    alias(libs.plugins.androidApplication)
}

kotlin {
    androidTarget {
        compilerOptions {
            jvmTarget.set(JvmTarget.JVM_17)
        }
    }

    jvm("desktop") {
        compilerOptions {
            jvmTarget.set(JvmTarget.JVM_21)
        }
    }

    // iOS 目标只在 macOS 上注册；Windows 开发机保留 iosMain 源码但不参与构建。
    if (System.getProperty("os.name").startsWith("Mac")) {
        iosX64()
        iosArm64()
        iosSimulatorArm64()
    }

    sourceSets {
        commonMain.dependencies {
            implementation(compose.runtime)
            implementation(compose.foundation)
            implementation(compose.material)
            implementation(compose.ui)
            implementation(compose.components.resources)
            implementation(libs.kotlinx.coroutines.core)
            implementation(libs.kotlinx.serialization.json)
            implementation(libs.salt.ui)
        }

        commonTest.dependencies {
            implementation(kotlin("test"))
        }

        val jvmSharedMain by creating {
            dependsOn(commonMain.get())
        }

        val desktopMain by getting {
            dependsOn(jvmSharedMain)
            dependencies {
                implementation(compose.desktop.currentOs)
                implementation(libs.kotlinx.coroutines.swing)
                implementation(libs.jna)
                implementation(libs.jna.platform)
            }
        }

        val androidMain by getting {
            dependsOn(jvmSharedMain)
            dependencies {
                implementation(libs.androidx.activity.compose)
                implementation(libs.androidx.core.ktx)
            }
        }
    }
}

android {
    namespace = "ai.githubforksync.compose"
    compileSdk = 37
    compileSdkMinor = 1

    defaultConfig {
        applicationId = "ai.githubforksync.compose"
        minSdk = 24
        targetSdk = 37
        versionCode = 1
        versionName = "0.1.0"
    }

    sourceSets["main"].manifest.srcFile("src/androidMain/AndroidManifest.xml")
    sourceSets["main"].res.srcDirs("src/androidMain/res")
    sourceSets["main"].jniLibs.srcDirs("src/androidMain/jniLibs")

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

compose.desktop {
    application {
        mainClass = "ai.githubforksync.compose.MainKt"
        jvmArgs += listOf(
            "-Xms32m",
            "-Xmx512m",
            "-XX:+UseSerialGC",
            "-XX:MaxMetaspaceSize=160m",
        )

        // JNI 动态库由 NativeLibrary 从 compose.application.resources.dir 或仓库 target 目录查找；
        // 不写入 java.library.path，避免 jpackage 配置里的反斜杠被转义。
        nativeDistributions {
            appResourcesRootDir.set(rootProject.layout.projectDirectory.dir("desktop-resources"))
            targetFormats(TargetFormat.AppImage)
            packageName = "GitHubForkSync"
            packageVersion = "0.1.0"
            description = "GitHub Fork Sync (Compose Multiplatform)"
            vendor = "github-fork-sync"

            windows {
                menuGroup = "GitHub Fork Sync"
                shortcut = true
            }
        }
    }
}
