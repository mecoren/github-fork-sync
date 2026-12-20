package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.platform.PlatformBackHandler
import ai.githubforksync.mobile.theme.UiPrefs
import ai.githubforksync.mobile.ui.components.GfsLeadingIcon
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import kotlin.math.abs

private enum class SettingsSubpage { Main, Theme, About }

@Composable
fun SettingsPage(
    controller: AppController,
    meta: MetaSnapshot,
    uiPrefs: UiPrefs,
    onUiPrefsChange: (UiPrefs) -> Unit,
    bottomPadding: Dp,
    actions: @Composable RowScope.() -> Unit,
    onSubpageChange: (Boolean) -> Unit = {},
) {
    var subpage by remember { mutableStateOf(SettingsSubpage.Main) }
    androidx.compose.runtime.LaunchedEffect(subpage) {
        onSubpageChange(subpage != SettingsSubpage.Main)
    }
    PlatformBackHandler(enabled = subpage != SettingsSubpage.Main) {
        subpage = SettingsSubpage.Main
    }
    when (subpage) {
        SettingsSubpage.Theme -> ThemeSettingsPage(
            controller = controller,
            meta = meta,
            uiPrefs = uiPrefs,
            onUiPrefsChange = onUiPrefsChange,
            bottomPadding = bottomPadding,
            onBack = { subpage = SettingsSubpage.Main },
        )

        SettingsSubpage.About -> AboutPage(
            controller = controller,
            meta = meta,
            bottomPadding = bottomPadding,
            onBack = { subpage = SettingsSubpage.Main },
        )

        SettingsSubpage.Main -> SettingsMainPage(
            controller = controller,
            meta = meta,
            bottomPadding = bottomPadding,
            actions = actions,
            onOpenTheme = { subpage = SettingsSubpage.Theme },
            onOpenAbout = { subpage = SettingsSubpage.About },
        )
    }
}

@Composable
private fun SettingsMainPage(
    controller: AppController,
    meta: MetaSnapshot,
    bottomPadding: Dp,
    actions: @Composable RowScope.() -> Unit,
    onOpenTheme: () -> Unit,
    onOpenAbout: () -> Unit,
) {
    val scrollBehavior = MiuixScrollBehavior()
    val backdrop = rememberPageBackdrop()
    GfsPageScaffold(
        title = "设置",
        backdrop = backdrop,
        scrollBehavior = scrollBehavior,
        actions = actions,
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
            item(key = "personalization_title") {
                SmallTitle(text = "个性化")
            }
            item(key = "personalization") {
                SettingsCard {
                    ArrowPreference(
                        title = "主题设置",
                        summary = "自定义外观",
                        startAction = { GfsLeadingIcon("theme") },
                        onClick = onOpenTheme,
                    )
                    val scales = listOf(1.0, 1.1, 1.25)
                    OverlayDropdownPreference(
                        items = listOf("100%", "110%", "125%"),
                        selectedIndex = scales.indices.minByOrNull { abs(scales[it] - meta.fontScale) } ?: 0,
                        title = "字号缩放",
                        summary = "按比例缩放全部文本",
                        startAction = { GfsLeadingIcon("rename") },
                        onSelectedIndexChange = { index ->
                            controller.dispatch(CoreCommand.SetFontScale(scales[index]))
                        },
                    )
                }
            }
            item(key = "sync_title") {
                SmallTitle(text = "同步")
            }
            item(key = "sync") {
                SettingsCard {
                    val values = listOf(2, 4, 8)
                    OverlayDropdownPreference(
                        items = listOf("2", "4", "8"),
                        selectedIndex = values.indices.minByOrNull { abs(values[it] - meta.concurrency) } ?: 1,
                        title = "并发数",
                        summary = "检查与同步时同时进行的网络请求数量",
                        startAction = { GfsLeadingIcon("processor") },
                        onSelectedIndexChange = { index ->
                            controller.dispatch(CoreCommand.SetConcurrency(values[index]))
                        },
                    )
                }
            }
            item(key = "other_title") {
                SmallTitle(text = "其他")
            }
            item(key = "other") {
                SettingsCard {
                    ArrowPreference(
                        title = "关于应用",
                        summary = "版本、框架与 GitHub API 文档",
                        startAction = { GfsLeadingIcon("info") },
                        onClick = onOpenAbout,
                    )
                }
            }
        }
    }
}

@Composable
internal fun SettingsCard(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Card(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp)
            .padding(bottom = 12.dp),
        insideMargin = PaddingValues(0.dp),
        colors = CardDefaults.defaultColors(),
        content = content,
    )
}
