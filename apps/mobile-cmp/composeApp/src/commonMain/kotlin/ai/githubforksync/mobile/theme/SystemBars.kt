package ai.githubforksync.mobile.theme

import androidx.compose.runtime.Composable

/** 按主题调整系统状态栏/导航栏图标明暗；由各平台实现。 */
@Composable
expect fun ApplySystemBars(dark: Boolean)
