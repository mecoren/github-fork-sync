plugins {
    alias(libs.plugins.kotlinMultiplatform) apply false
    alias(libs.plugins.composeMultiplatform) apply false
    alias(libs.plugins.composeCompiler) apply false
    alias(libs.plugins.kotlinSerialization) apply false
    alias(libs.plugins.androidApplication) apply false
}

// createDistributable 不需要 WiX；当前网络的 wix311.zip 下载不完整，跳过无关任务。
tasks.matching { it.name == "unzipWix" }.configureEach { enabled = false }
