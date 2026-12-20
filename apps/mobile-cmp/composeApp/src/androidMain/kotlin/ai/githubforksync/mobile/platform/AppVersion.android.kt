package ai.githubforksync.mobile.platform

import ai.githubforksync.mobile.BuildConfig

internal actual fun platformAppVersion(fallback: String): String = BuildConfig.VERSION_NAME
