package ai.githubforksync.mobile.platform

/** 应用展示版本：Android 取 BuildConfig.VERSION_NAME，桌面预览读取 version.properties。 */
internal expect fun platformAppVersion(fallback: String): String
