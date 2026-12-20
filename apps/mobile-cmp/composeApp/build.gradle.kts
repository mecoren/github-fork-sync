import java.util.Properties
import org.jetbrains.compose.desktop.application.dsl.TargetFormat
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// AppImage 不需要 WiX，但 Compose 1.13 的 createDistributable 会校验该目录存在。
rootProject.layout.projectDirectory.dir("build/wix311").asFile.mkdirs()

val versionProps = Properties().apply {
    val file = rootProject.file("version.properties")
    if (file.isFile) file.inputStream().use(::load)
}
val baseVersionName = versionProps.getProperty("VERSION_NAME", "0.2.1")
val versionCodeValue = versionProps.getProperty("VERSION_CODE", "3").toInt()
val channel = providers.gradleProperty("channel")
    .orElse(providers.environmentVariable("MOBILE_CMP_CHANNEL"))
    .getOrElse("stable")
val betaNumber = providers.gradleProperty("betaNumber")
    .orElse(providers.environmentVariable("MOBILE_CMP_BETA_NUMBER"))
    .getOrElse("1")
val isBeta = channel == "beta"
val versionNameValue = if (isBeta) "$baseVersionName-beta.$betaNumber" else baseVersionName

// 正式签名只从环境变量或本机忽略的 local.properties 读取，禁止写入仓库。
val localSigning = Properties().apply {
    val file = rootProject.file("local.properties")
    if (file.isFile) file.inputStream().use(::load)
}
fun signingValue(key: String): String? =
    providers.environmentVariable("MOBILE_CMP_$key").orNull
        ?: localSigning.getProperty("mobileCmp.$key")

val releaseKeystore = signingValue("KEYSTORE_PATH")?.takeIf { it.isNotBlank() }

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
            freeCompilerArgs.add("-Xexpect-actual-classes")
        }
    }

    jvm("desktop") {
        compilerOptions {
            jvmTarget.set(JvmTarget.JVM_21)
            freeCompilerArgs.add("-Xexpect-actual-classes")
        }
    }

    // iOS 目标只在 macOS 上注册；Windows 开发机保留结构，不做编译验证。
    if (System.getProperty("os.name").startsWith("Mac")) {
        iosX64()
        iosArm64()
        iosSimulatorArm64()
    }

    sourceSets {
        commonMain.dependencies {
            implementation(compose.runtime)
            implementation(compose.foundation)
            implementation(compose.animation)
            implementation(compose.ui)
            implementation(libs.kotlinx.coroutines.core)
            implementation(libs.kotlinx.serialization.json)
            implementation(libs.miuix.ui)
            implementation(libs.miuix.preference)
            implementation(libs.miuix.glass)
            implementation(libs.miuix.blur)
            implementation(libs.miuix.material)
            implementation(libs.miuix.icons.symbol)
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
                implementation(libs.rustls.platform.verifier)
            }
        }
    }
}

android {
    namespace = "ai.githubforksync.mobile"
    compileSdk = 37
    compileSdkMinor = 2

    defaultConfig {
        applicationId = "ai.githubforksync.mobile"
        minSdk = 24
        targetSdk = 37
        versionCode = versionCodeValue
        versionName = versionNameValue
        buildConfigField("String", "VERSION_NAME", "\"$versionNameValue\"")
        buildConfigField("int", "VERSION_CODE", versionCodeValue.toString())
        buildConfigField("boolean", "IS_BETA", isBeta.toString())
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = signingValue("KEYSTORE_PASSWORD")
                keyAlias = signingValue("KEY_ALIAS")
                keyPassword = signingValue("KEY_PASSWORD")
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
            versionNameSuffix = "-debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            // 未配置正式签名时回退 debug 签名，仅用于本地冒烟；CI 正式发布强制校验正式签名。
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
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
        jniLibs.useLegacyPackaging = true
    }

    buildFeatures {
        buildConfig = true
    }
}

compose.desktop {
    application {
        mainClass = "ai.githubforksync.mobile.MainKt"
        jvmArgs += listOf(
            "-Xms32m",
            "-Xmx512m",
            "-XX:+UseSerialGC",
            "-XX:MaxMetaspaceSize=160m",
        )

        nativeDistributions {
            appResourcesRootDir.set(rootProject.layout.projectDirectory.dir("desktop-resources"))
            targetFormats(TargetFormat.AppImage)
            packageName = "GitHubForkSyncMobile"
            packageVersion = baseVersionName
            description = "GitHub Fork Sync (Compose Multiplatform mobile)"
            vendor = "github-fork-sync"

            windows {
                menuGroup = "GitHub Fork Sync"
                shortcut = true
            }
        }
    }
}
