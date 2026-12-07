package ai.githubforksync.compose.platform

import androidx.compose.runtime.Composable

/** Android 返回键；桌面端忽略。 */
@Composable
expect fun PlatformBackHandler(enabled: Boolean, onBack: () -> Unit)
