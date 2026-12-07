package ai.githubforksync.compose.platform

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri

/** 由 MainActivity 注入 application context；避免在 common 层持有 Activity。 */
object AndroidPlatformContext {
    var application: Context? = null
}

actual fun copyToClipboard(text: String) {
    val context = AndroidPlatformContext.application ?: return
    val manager = context.getSystemService(ClipboardManager::class.java) ?: return
    manager.setPrimaryClip(ClipData.newPlainText("", text))
}

actual fun openUrl(url: String) {
    val context = AndroidPlatformContext.application ?: return
    val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    context.startActivity(intent)
}
