package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.theme.CustomThemeColorIndex
import ai.githubforksync.mobile.theme.PaletteStyleLabels
import ai.githubforksync.mobile.theme.ThemeColorLabels
import ai.githubforksync.mobile.theme.UiPrefs
import ai.githubforksync.mobile.theme.customColorHex
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsLeadingIcon
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.GfsTopBarIconButton
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.overlay.OverlayDialog
import top.yukonga.miuix.kmp.preference.OverlayDropdownPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference

private val DarkThemeLabels = listOf("跟随系统", "总是开启", "总是关闭")

@Composable
fun ThemeSettingsPage(
    controller: AppController,
    meta: MetaSnapshot,
    uiPrefs: UiPrefs,
    onUiPrefsChange: (UiPrefs) -> Unit,
    bottomPadding: Dp,
    onBack: () -> Unit,
) {
    val scrollBehavior = MiuixScrollBehavior()
    val backdrop = rememberPageBackdrop()
    val showCustomDialog = remember { mutableStateOf(false) }

    GfsPageScaffold(
        title = "主题设置",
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
            item(key = "appearance_title") {
                SmallTitle(text = "外观")
            }
            item(key = "appearance") {
                SettingsCard {
                    SwitchPreference(
                        title = "系统主题色",
                        checked = uiPrefs.dynamicColor,
                        startAction = { GfsLeadingIcon("theme") },
                        onCheckedChange = { checked ->
                            onUiPrefsChange(uiPrefs.copy(dynamicColor = checked))
                        },
                    )
                    if (!uiPrefs.dynamicColor) {
                        OverlayDropdownPreference(
                            items = ThemeColorLabels,
                            selectedIndex = uiPrefs.themeColor.coerceIn(0, ThemeColorLabels.lastIndex),
                            title = "主题颜色",
                            startAction = { GfsLeadingIcon("highlighter-pen") },
                            onSelectedIndexChange = { index ->
                                onUiPrefsChange(uiPrefs.copy(themeColor = index))
                                if (index == CustomThemeColorIndex) showCustomDialog.value = true
                            },
                        )
                        if (uiPrefs.themeColor != 0) {
                            OverlayDropdownPreference(
                                items = PaletteStyleLabels,
                                selectedIndex = uiPrefs.paletteStyle.coerceIn(0, PaletteStyleLabels.lastIndex),
                                title = "调色风格",
                                startAction = { GfsLeadingIcon("custom") },
                                onSelectedIndexChange = { index ->
                                    onUiPrefsChange(uiPrefs.copy(paletteStyle = index))
                                },
                            )
                        }
                    }
                    val darkThemeIndex = when (meta.theme) {
                        "dark" -> 1
                        "light" -> 2
                        else -> 0
                    }
                    OverlayDropdownPreference(
                        items = DarkThemeLabels,
                        selectedIndex = darkThemeIndex,
                        title = "深色主题",
                        startAction = { GfsLeadingIcon("display-brightness") },
                        onSelectedIndexChange = { index ->
                            controller.dispatch(
                                CoreCommand.SetTheme(
                                    when (index) {
                                        1 -> "dark"
                                        2 -> "light"
                                        else -> "system"
                                    },
                                ),
                            )
                        },
                    )
                    if (meta.theme != "light") {
                        SwitchPreference(
                            title = "纯黑背景",
                            checked = uiPrefs.pureBlack,
                            startAction = { GfsLeadingIcon("background") },
                            onCheckedChange = { checked ->
                                onUiPrefsChange(uiPrefs.copy(pureBlack = checked))
                            },
                        )
                    }
                }
            }
            item(key = "navigation_title") {
                SmallTitle(text = "导航与动画")
            }
            item(key = "navigation") {
                SettingsCard {
                    SwitchPreference(
                        title = "底栏切换触感",
                        summary = "切换底栏页面时提供振动反馈",
                        checked = uiPrefs.bottomBarHaptics,
                        startAction = { GfsLeadingIcon("sound-vibration") },
                        onCheckedChange = { checked ->
                            onUiPrefsChange(uiPrefs.copy(bottomBarHaptics = checked))
                        },
                    )
                }
            }
        }
    }

    if (showCustomDialog.value) {
        CustomThemeColorDialog(
            initialHex = uiPrefs.customColorHex(),
            onDismiss = { showCustomDialog.value = false },
            onConfirm = { hex ->
                onUiPrefsChange(
                    uiPrefs.copy(
                        themeColor = CustomThemeColorIndex,
                        customColor = 0xFF000000L or hex.toLong(16),
                    ),
                )
                showCustomDialog.value = false
            },
        )
    }
}

@Composable
private fun CustomThemeColorDialog(
    initialHex: String,
    onDismiss: () -> Unit,
    onConfirm: (String) -> Unit,
) {
    val text = rememberTextFieldState(initialHex)
    val focusRequest = remember { FocusRequester() }
    val hex = text.text.toString()
    val canSave = hex.length == 6
    LaunchedEffect(Unit) {
        try {
            focusRequest.requestFocus()
        } catch (_: Throwable) {
            // 对话框尚未挂载焦点节点时忽略自动聚焦失败。
        }
    }
    OverlayDialog(
        show = true,
        title = "自定义主题颜色",
        onDismissRequest = onDismiss,
    ) {
        TextField(
            state = text,
            modifier = Modifier.fillMaxWidth().focusRequester(focusRequest),
            inputTransformation = InputTransformation {
                val chars = asCharSequence()
                if (chars.length > 6 || chars.any { it !in '0'..'9' && it !in 'a'..'f' && it !in 'A'..'F' }) {
                    revertAllChanges()
                }
            },
            label = "6650A4",
            useLabelAsPlaceholder = true,
            lineLimits = TextFieldLineLimits.SingleLine,
        )
        Spacer(Modifier.height(12.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GfsButton(
                text = "取消",
                tone = GfsButtonTone.Secondary,
                modifier = Modifier.weight(1f),
                onClick = onDismiss,
            )
            GfsButton(
                text = "保存",
                tone = GfsButtonTone.Primary,
                enabled = canSave,
                modifier = Modifier.weight(1f),
                onClick = { onConfirm(hex) },
            )
        }
    }
}
