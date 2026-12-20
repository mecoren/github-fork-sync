package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.platform.openUrl
import ai.githubforksync.mobile.platform.platformAppVersion
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.ui.components.GfsLeadingIcon
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.GfsTopBarIconButton
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun AboutPage(
    controller: AppController,
    meta: MetaSnapshot,
    bottomPadding: Dp,
    onBack: () -> Unit,
) {
    val scrollBehavior = MiuixScrollBehavior()
    val backdrop = rememberPageBackdrop()
    val colors = MiuixTheme.colorScheme
    GfsPageScaffold(
        title = "关于应用",
        backdrop = backdrop,
        scrollBehavior = scrollBehavior,
        expandable = false,
        navigationIcon = {
            GfsTopBarIconButton(
                icon = "chevron-left",
                contentDescription = "返回",
                onClick = onBack,
            )
        },
    ) { padding ->
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .nestedScroll(scrollBehavior.nestedScrollConnection),
            contentPadding = PaddingValues(
                top = padding.calculateTopPadding(),
                bottom = bottomPadding,
            ),
        ) {
            item(key = "hero") {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(top = 32.dp, bottom = 24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        Modifier.size(84.dp).background(colors.primary.copy(alpha = 0.14f), RoundedCornerShape(24.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        GfsIcon("git-fork", 40.dp, colors.primary)
                    }
                    Text(
                        text = "GitHub Fork 同步",
                        style = MiuixTheme.textStyles.title2,
                        fontWeight = FontWeight.SemiBold,
                        color = colors.onSurface,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = "版本 ${platformAppVersion(controller.appVersion())}",
                        style = MiuixTheme.textStyles.footnote1,
                        color = colors.onSurfaceVariantSummary,
                        textAlign = TextAlign.Center,
                    )
                }
            }
            item(key = "about_options") {
                SettingsCard {
                    BasicComponent(
                        title = "技术栈",
                        summary = "Rust + Compose Multiplatform · Miuix",
                        startAction = { GfsLeadingIcon("processor") },
                    )
                    ArrowPreference(
                        title = "GitHub API 文档",
                        summary = "https://docs.github.com/rest",
                        startAction = { GfsLeadingIcon("link") },
                        onClick = { openUrl("https://docs.github.com/rest") },
                    )
                }
            }
            if (meta.fixture) {
                item(key = "fixture_hint") {
                    SettingsCard {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            GfsIcon("triangle-alert", 18.dp, colors.error)
                            Text(
                                text = "演示模式：500 条模拟仓库，检查与同步为本地模拟",
                                style = MiuixTheme.textStyles.footnote1,
                                color = colors.error,
                            )
                        }
                    }
                }
            }
            item(key = "bottom_space") {
                Spacer(Modifier.height(8.dp))
            }
        }
    }
}
