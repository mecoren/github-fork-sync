package ai.githubforksync.compose.platform

/** 桌面窗口外观（Mica/暗色/圆角）；移动端为空实现。 */
expect fun applyDesktopWindowTheme(dark: Boolean, opaque: Boolean)
