package ai.githubforksync.compose.platform

/** 平台剪贴板与浏览器打开；由桌面/Android 分别实现。 */
expect fun copyToClipboard(text: String)

expect fun openUrl(url: String)
