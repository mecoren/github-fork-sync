package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsCard
import ai.githubforksync.compose.ui.components.GfsPageHeader
import ai.githubforksync.compose.ui.components.GfsSegment
import ai.githubforksync.compose.ui.components.GfsSegmented
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlin.math.abs

@Composable
fun SettingsPage(controller: AppController, meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current

    Column(
        Modifier.fillMaxSize().padding(
            start = GfsMetrics.PAGE_PADDING.dp,
            end = GfsMetrics.PAGE_PADDING.dp,
            top = GfsMetrics.PAGE_PADDING.dp,
            bottom = 96.dp,
        ),
    ) {
        GfsPageHeader(title = "设置", subtitle = "外观、字号、并发与关于信息")
        Spacer(Modifier.height(12.dp))

        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            SettingCard(
                title = "外观",
                hint = "跟随系统或强制使用亮色/暗色主题",
            ) {
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("system", "跟随系统", "monitor"),
                        GfsSegment("light", "亮色", "sun"),
                        GfsSegment("dark", "暗色", "moon"),
                    ),
                    selectedIndex = when (meta.theme) {
                        "light" -> 1
                        "dark" -> 2
                        else -> 0
                    },
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index ->
                        val theme = when (index) {
                            1 -> "light"
                            2 -> "dark"
                            else -> "system"
                        }
                        controller.dispatch(CoreCommand.SetTheme(theme))
                    },
                )
            }

            SettingCard(
                title = "字号缩放",
                hint = "界面文字按比例缩放，便于高 DPI 屏幕阅读",
            ) {
                val scales = listOf(1.0, 1.1, 1.25)
                val selected = scales.indices.minByOrNull { abs(scales[it] - meta.fontScale) } ?: 0
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("100", "100%"),
                        GfsSegment("110", "110%"),
                        GfsSegment("125", "125%"),
                    ),
                    selectedIndex = selected,
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index ->
                        controller.dispatch(CoreCommand.SetFontScale(scales[index]))
                    },
                )
            }

            SettingCard(
                title = "并发数",
                hint = "检查与同步时同时发起的 GitHub 请求数",
            ) {
                val values = listOf(2, 4, 8)
                val selected = values.indices.minByOrNull { abs(values[it] - meta.concurrency) } ?: 1
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("2", "2"),
                        GfsSegment("4", "4"),
                        GfsSegment("8", "8"),
                    ),
                    selectedIndex = selected,
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index ->
                        controller.dispatch(CoreCommand.SetConcurrency(values[index]))
                    },
                )
            }

            GfsCard {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        GfsIcon(name = "info", size = 20.dp, color = palette.accent)
                        BasicText(
                            text = "GitHub Fork 同步 ${controller.appVersion()}",
                            style = type.style(13f, palette.ink),
                        )
                    }
                    Spacer(Modifier.height(6.dp))
                    BasicText(
                        text = "Rust + Compose Multiplatform · 跨平台应用",
                        style = type.style(12f, palette.muted),
                    )
                    Spacer(Modifier.height(10.dp))
                    GfsButton(
                        text = "GitHub API 文档",
                        tone = GfsTone.Plain,
                        icon = "square-arrow-out-up-right",
                        onClick = {
                            openUrl("https://docs.github.com/rest/branches/branches")
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun SettingCard(
    title: String,
    hint: String,
    control: @Composable () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    GfsCard {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Column(Modifier.width(220.dp)) {
                BasicText(text = title, style = type.style(13f, palette.ink))
                BasicText(
                    text = hint,
                    style = type.style(12f, palette.muted),
                )
            }
            Spacer(Modifier.weight(1f))
            control()
        }
    }
}
