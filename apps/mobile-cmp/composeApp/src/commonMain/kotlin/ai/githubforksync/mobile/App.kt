package ai.githubforksync.mobile

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.defaultBridgeConfig
import ai.githubforksync.mobile.theme.ApplySystemBars
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsSpinner
import ai.githubforksync.mobile.theme.GfsTheme
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.UiPrefs
import ai.githubforksync.mobile.theme.loadUiPrefs
import ai.githubforksync.mobile.theme.resolvedDark
import ai.githubforksync.mobile.theme.saveUiPrefs
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.shell.MobileShell
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.MiuixTheme

/** Android 入口：先画启动壳，再在后台线程完成 Keystore、JNI 与首帧数据初始化。 */
@Composable
fun App() {
    var controller by remember { mutableStateOf<AppController?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var attempt by remember { mutableIntStateOf(0) }

    LaunchedEffect(attempt) {
        error = null
        val result = runCatching {
            withContext(Dispatchers.Default) {
                AppController(defaultBridgeConfig())
            }
        }
        result.onSuccess { controller = it }
        result.onFailure { error = it.message ?: it::class.simpleName ?: "初始化失败" }
    }

    val active = controller
    DisposableEffect(active) {
        onDispose { active?.close() }
    }

    if (active != null) {
        MobileCmpApp(active)
    } else {
        val dark = remember { resolvedDark("system") }
        ApplySystemBars(dark)
        GfsTheme(dark = dark, fontScale = 1f) {
            SplashScreen(error = error, onRetry = { attempt += 1 })
        }
    }
}

@Composable
fun MobileCmpApp(controller: AppController) {
    val meta by controller.meta.collectAsState()
    val rows by controller.rows.collectAsState()
    var uiPrefs by remember { mutableStateOf(loadUiPrefs()) }
    val dark = remember(meta.theme) { resolvedDark(meta.theme) }
    ApplySystemBars(dark)
    GfsTheme(dark = dark, fontScale = meta.fontScale.toFloat(), uiPrefs = uiPrefs) {
        MobileShell(
            controller = controller,
            meta = meta,
            rows = rows,
            uiPrefs = uiPrefs,
            onUiPrefsChange = { updated ->
                uiPrefs = updated
                saveUiPrefs(updated)
            },
        )
    }
}

@Composable
private fun SplashScreen(error: String?, onRetry: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val colors = MiuixTheme.colorScheme
    Box(
        modifier = Modifier.fillMaxSize().background(colors.surface),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Box(
                Modifier
                    .size(72.dp)
                    .background(palette.iconTile, RoundedCornerShape(22.dp)),
                contentAlignment = Alignment.Center,
            ) {
                GfsIcon("git-fork", 34.dp, palette.accent)
            }
            Spacer(Modifier.height(16.dp))
            Text(
                text = "GitHub Fork 同步",
                style = MiuixTheme.textStyles.title2,
                fontWeight = FontWeight.SemiBold,
                color = colors.onSurface,
            )
            Spacer(Modifier.height(12.dp))
            if (error == null) {
                GfsSpinner(size = 22.dp, color = colors.primary)
            } else {
                Text(
                    text = "初始化失败：$error",
                    style = MiuixTheme.textStyles.body2,
                    color = colors.error,
                    modifier = Modifier.padding(horizontal = 32.dp),
                )
                Spacer(Modifier.height(12.dp))
                GfsButton(
                    text = "重试",
                    tone = GfsButtonTone.Primary,
                    icon = "refresh-cw",
                    onClick = onRetry,
                )
            }
        }
    }
}
