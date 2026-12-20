package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.platform.openUrl
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsSegmented
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun SettingsPage(
    controller: AppController,
    meta: MetaSnapshot,
    bottomPadding: Dp,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = bottomPadding)),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText(
            text = "偏好设置",
            style = type.display(22f, palette.ink),
            modifier = Modifier.padding(start = 4.dp),
        )
        BasicText(
            text = "外观、字号、并发与关于信息，修改后立即生效并持久化。",
            style = type.style(13f, palette.muted),
            modifier = Modifier.padding(start = 4.dp),
        )
        Spacer(Modifier.height(2.dp))

        MiuixSettingsCard {
            SettingsBlock(
                icon = "monitor",
                title = "外观",
                subtitle = "跟随系统时会随设备亮暗模式自动切换。",
            ) {
                GfsSegmented(
                    options = listOf("跟随系统", "亮色", "暗色"),
                    selectedIndex = when (meta.theme) {
                        "light" -> 1
                        "dark" -> 2
                        else -> 0
                    },
                    onSelect = { index ->
                        controller.dispatch(
                            CoreCommand.SetTheme(
                                when (index) {
                                    1 -> "light"
                                    2 -> "dark"
                                    else -> "system"
                                },
                            ),
                        )
                    },
                )
            }
            SettingsDivider()
            SettingsBlock(
                icon = "contrast",
                title = "字号缩放",
                subtitle = "按比例缩放全部文本，与桌面端使用同一套字号阶梯。",
            ) {
                val scales = listOf(1.0, 1.1, 1.25)
                GfsSegmented(
                    options = listOf("100%", "110%", "125%"),
                    selectedIndex = scales.indices.minByOrNull { abs(scales[it] - meta.fontScale) } ?: 0,
                    onSelect = { index ->
                        controller.dispatch(CoreCommand.SetFontScale(scales[index]))
                    },
                )
            }
            SettingsDivider()
            SettingsBlock(
                icon = "list",
                title = "并发数",
                subtitle = "检查与同步时同时进行的网络请求数量。",
            ) {
                val values = listOf(2, 4, 8)
                GfsSegmented(
                    options = listOf("2", "4", "8"),
                    selectedIndex = values.indices.minByOrNull { abs(values[it] - meta.concurrency) } ?: 1,
                    onSelect = { index ->
                        controller.dispatch(CoreCommand.SetConcurrency(values[index]))
                    },
                )
            }
        }

        MiuixSettingsCard {
            Column(
                modifier = Modifier.fillMaxWidth().padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Box(
                        Modifier.size(40.dp).background(palette.iconTile, RoundedCornerShape(12.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        GfsIcon("book", 20.dp, palette.accent)
                    }
                    Column(Modifier.weight(1f)) {
                        BasicText(
                            text = "GitHub Fork Sync ${controller.appVersion()}",
                            style = type.style(15f, palette.ink, weight = FontWeight.SemiBold),
                        )
                        BasicText(
                            text = "Rust + Compose Multiplatform · Miuix + SaltUI",
                            style = type.style(12.5f, palette.muted),
                        )
                    }
                }
                if (meta.fixture) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(palette.warning.copy(alpha = 0.12f), RoundedCornerShape(12.dp))
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        GfsIcon("triangle-alert", 16.dp, palette.warning)
                        BasicText(
                            text = "演示模式：500 条模拟仓库，检查与同步为本地模拟",
                            style = type.style(12.5f, palette.warning),
                        )
                    }
                }
                GfsButton(
                    text = "GitHub API 文档",
                    icon = "square-arrow-out-up-right",
                    tone = GfsButtonTone.Secondary,
                    modifier = Modifier.fillMaxWidth(),
                    onClick = { openUrl("https://docs.github.com/rest") },
                )
            }
        }
        Spacer(Modifier.height(4.dp))
    }
}

@Composable
private fun MiuixSettingsCard(content: @Composable ColumnScope.() -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        cornerRadius = 18.dp,
        insideMargin = PaddingValues(0.dp),
        colors = CardDefaults.defaultColors(MiuixTheme.colorScheme.surfaceContainer),
        content = content,
    )
}

@Composable
private fun SettingsBlock(
    icon: String,
    title: String,
    subtitle: String,
    content: @Composable () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = Modifier.fillMaxWidth().padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(
                Modifier.size(40.dp).background(palette.iconTile, RoundedCornerShape(12.dp)),
                contentAlignment = Alignment.Center,
            ) {
                GfsIcon(icon, 20.dp, palette.accent)
            }
            Column(Modifier.weight(1f)) {
                BasicText(text = title, style = type.style(15f, palette.ink, weight = FontWeight.SemiBold))
                BasicText(text = subtitle, style = type.style(12.5f, palette.muted, lineHeight = 1.35f))
            }
        }
        content()
    }
}

@Composable
private fun SettingsDivider() {
    val palette = LocalGfsTheme.current.palette
    Box(Modifier.fillMaxWidth().padding(horizontal = 14.dp).height(1.dp).background(palette.stroke))
}
