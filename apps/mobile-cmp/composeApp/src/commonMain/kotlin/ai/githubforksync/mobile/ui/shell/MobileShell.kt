package ai.githubforksync.mobile.ui.shell

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.EffectDto
import ai.githubforksync.mobile.core.MenuDto
import ai.githubforksync.mobile.core.MenuItemDto
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.RowsSnapshot
import ai.githubforksync.mobile.core.TokenDto
import ai.githubforksync.mobile.platform.PlatformBackHandler
import ai.githubforksync.mobile.platform.copyToClipboard
import ai.githubforksync.mobile.platform.openUrl
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsSpinner
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.UiPrefs
import ai.githubforksync.mobile.theme.gfsIconVector
import ai.githubforksync.mobile.ui.components.GfsBottomSheet
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsConfirmDialog
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.GfsTopBarIconButton
import ai.githubforksync.mobile.ui.components.GfsToast
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import ai.githubforksync.mobile.ui.pages.ColumnsSheet
import ai.githubforksync.mobile.ui.pages.DetailSheet
import ai.githubforksync.mobile.ui.pages.DetailSideOverlay
import ai.githubforksync.mobile.ui.pages.ReposPage
import ai.githubforksync.mobile.ui.pages.SettingsPage
import ai.githubforksync.mobile.ui.pages.TokensPage
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch
import top.yukonga.miuix.kmp.basic.BasicComponent
import top.yukonga.miuix.kmp.basic.BasicComponentColors
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.ButtonDefaults
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.NavigationRail
import top.yukonga.miuix.kmp.basic.NavigationRailItem
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.glass.GlassNavigationBar
import top.yukonga.miuix.kmp.glass.GlassNavigationItem
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.utils.springAnimateToPage

private data class MobilePage(val key: String, val label: String, val icon: String)

private val MobilePages = listOf(
    MobilePage("repos", "仓库", "git-fork"),
    MobilePage("tokens", "令牌", "key-round"),
    MobilePage("settings", "设置", "settings"),
)

/** 手机底栏为 OS4 玻璃胶囊；平板使用左侧 Miuix 导航栏。页面支持左右滑动切换。 */
@Composable
fun MobileShell(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    uiPrefs: UiPrefs,
    onUiPrefsChange: (UiPrefs) -> Unit,
) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    val scope = rememberCoroutineScope()
    val haptics = LocalHapticFeedback.current
    val searchFocus = remember { FocusRequester() }
    var columnsOpen by remember { mutableStateOf(false) }
    var settingsSubpageOpen by remember { mutableStateOf(false) }
    val shellBackdrop = rememberPageBackdrop()
    val initialIndex = MobilePages.indexOfFirst { it.key == meta.page }.coerceAtLeast(0)
    val pagerState = rememberPagerState(initialPage = initialIndex) { MobilePages.size }
    var selectedIndex by remember { mutableIntStateOf(initialIndex) }
    val currentPageKey by rememberUpdatedState(meta.page)

    LaunchedEffect(controller) {
        controller.effects.collect { effect ->
            applyEffect(effect, searchFocus)
        }
    }

    LaunchedEffect(meta.page) {
        val target = MobilePages.indexOfFirst { it.key == meta.page }
        if (target >= 0 && target != selectedIndex) {
            selectedIndex = target
            pagerState.springAnimateToPage(target)
        }
    }

    LaunchedEffect(pagerState) {
        // 首帧 settledPage 在 Pager 完成布局前可能仍是 0，直接上报会把启动页重置为仓库页。
        snapshotFlow { pagerState.settledPage }
            .distinctUntilChanged()
            .drop(1)
            .collect { settled ->
                if (settled in MobilePages.indices) {
                    if (selectedIndex != settled) selectedIndex = settled
                    val key = MobilePages[settled].key
                    if (key != currentPageKey) {
                        controller.dispatch(CoreCommand.SetPage(key))
                    }
                }
            }
    }

    val selectPage: (Int) -> Unit = { index ->
        if (index in MobilePages.indices && index != selectedIndex) {
            if (uiPrefs.bottomBarHaptics) {
                haptics.performHapticFeedback(HapticFeedbackType.SegmentTick)
            }
            selectedIndex = index
            controller.dispatch(CoreCommand.SetPage(MobilePages[index].key))
            scope.launch { pagerState.springAnimateToPage(index) }
        }
    }

    val detailOpen = meta.page == "repos" && meta.detailsShown && meta.detail != null
    val backEnabled = meta.dialog != null || meta.menu != null || meta.tokenMenuOpen || columnsOpen || detailOpen
    PlatformBackHandler(enabled = backEnabled) {
        when {
            meta.dialog != null -> controller.dispatch(CoreCommand.CloseDialog)
            meta.menu != null -> controller.dispatch(CoreCommand.CloseTableMenu)
            meta.tokenMenuOpen -> controller.dispatch(CoreCommand.CloseTokenMenu)
            columnsOpen -> columnsOpen = false
            detailOpen -> controller.dispatch(CoreCommand.ToggleDetails)
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize().background(colors.surface)) {
        val wide = maxWidth >= 600.dp
        val panelWidth = (maxWidth * 0.42f).coerceIn(300.dp, 560.dp)
        val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
        val barBottomPad = maxOf(24.dp, navBottom + 8.dp)
        val pageBottomPadding = if (wide) 96.dp else barBottomPad + 114.dp
        // 仓库页空态（无 Token / 无匹配结果）隐藏悬浮状态胶囊，避免遮挡空态主操作按钮。
        val showStatusCapsule = !(meta.page == "repos" && meta.viewLen == 0 && !meta.loading)

        LaunchedEffect(maxWidth) {
            delay(16)
            controller.setViewportWidth(maxWidth.value.toDouble())
        }

        val pageActions: @Composable RowScope.() -> Unit = {
            val dark = LocalGfsTheme.current.dark
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TokenPill(
                    meta = meta,
                    onClick = {
                        if (meta.tokens.isEmpty()) {
                            selectPage(1)
                        } else {
                            controller.dispatch(CoreCommand.ToggleTokenMenu)
                        }
                    },
                )
                GfsTopBarIconButton(
                    icon = if (dark) "sun" else "moon",
                    contentDescription = if (dark) "切换到亮色主题" else "切换到暗色主题",
                    onClick = {
                        val next = if (dark) "light" else "dark"
                        controller.dispatch(CoreCommand.SetTheme(next))
                    },
                )
            }
        }

        Scaffold(
            modifier = Modifier.fillMaxSize(),
            containerColor = colors.surface,
            contentWindowInsets = WindowInsets(0, 0, 0, 0),
        ) { _ ->
            Box(Modifier.fillMaxSize()) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .then(if (shellBackdrop != null) Modifier.layerBackdrop(shellBackdrop) else Modifier),
                ) {
                    if (wide) {
                        Row(Modifier.fillMaxSize()) {
                            NavigationRail(
                                color = colors.surface,
                                showDivider = true,
                                defaultWindowInsetsPadding = false,
                                modifier = Modifier.windowInsetsPadding(
                                    WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical + WindowInsetsSides.Start),
                                ),
                                header = {
                                    Box(
                                        Modifier.padding(vertical = 14.dp).size(44.dp).background(
                                            palette.iconTile,
                                            RoundedCornerShape(14.dp),
                                        ),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        GfsIcon("git-fork", 22.dp, palette.accent)
                                    }
                                },
                            ) {
                                MobilePages.forEachIndexed { index, item ->
                                    NavigationRailItem(
                                        selected = selectedIndex == index,
                                        onClick = { selectPage(index) },
                                        icon = remember(item.icon) { gfsIconVector(item.icon) },
                                        label = item.label,
                                    )
                                }
                            }
                            PagePager(
                                controller = controller,
                                meta = meta,
                                rows = rows,
                                uiPrefs = uiPrefs,
                                onUiPrefsChange = onUiPrefsChange,
                                pagerState = pagerState,
                                searchFocus = searchFocus,
                                bottomPadding = pageBottomPadding,
                                settingsBottomPadding = if (settingsSubpageOpen) 24.dp else pageBottomPadding,
                                pageActions = pageActions,
                                onOpenColumns = { columnsOpen = true },
                                onSettingsSubpageChange = { settingsSubpageOpen = it },
                                userScrollEnabled = !settingsSubpageOpen,
                                modifier = Modifier.weight(1f).fillMaxHeight(),
                            )
                        }
                    } else {
                        PagePager(
                            controller = controller,
                            meta = meta,
                            rows = rows,
                            uiPrefs = uiPrefs,
                            onUiPrefsChange = onUiPrefsChange,
                            pagerState = pagerState,
                            searchFocus = searchFocus,
                            bottomPadding = pageBottomPadding,
                            settingsBottomPadding = if (settingsSubpageOpen) 24.dp else pageBottomPadding,
                            pageActions = pageActions,
                            onOpenColumns = { columnsOpen = true },
                            onSettingsSubpageChange = { settingsSubpageOpen = it },
                            userScrollEnabled = !settingsSubpageOpen,
                            modifier = Modifier.fillMaxSize(),
                        )
                    }
                }

                if (!wide && !settingsSubpageOpen) {
                    val navItems = remember {
                        MobilePages.map { GlassNavigationItem(icon = gfsIconVector(it.icon), label = it.label) }
                    }
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .fillMaxWidth()
                            .windowInsetsPadding(
                                WindowInsets.displayCutout.union(WindowInsets.navigationBars)
                                    .only(WindowInsetsSides.Horizontal),
                            )
                            .padding(horizontal = 16.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        GlassNavigationBar(
                            items = navItems,
                            selectedIndex = selectedIndex,
                            onSelect = selectPage,
                            backdrop = shellBackdrop,
                            defaultWindowInsetsPadding = false,
                            modifier = Modifier
                                .padding(bottom = barBottomPad)
                                .widthIn(max = 520.dp),
                        )
                    }
                    if (showStatusCapsule) {
                        StatusCapsule(
                            meta = meta,
                            modifier = Modifier
                                .align(Alignment.BottomCenter)
                                .padding(start = 16.dp, end = 16.dp, bottom = barBottomPad + 62.dp),
                        )
                    }
                } else if (wide && !settingsSubpageOpen && showStatusCapsule) {
                    StatusCapsule(
                        meta = meta,
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .windowInsetsPadding(WindowInsets.navigationBars)
                            .padding(start = 16.dp, end = 16.dp, bottom = 16.dp),
                    )
                }

                if (detailOpen) {
                    if (wide) {
                        DetailSideOverlay(
                            controller = controller,
                            meta = meta,
                            onClose = { controller.dispatch(CoreCommand.ToggleDetails) },
                            panelWidth = panelWidth,
                        )
                    } else {
                        DetailSheet(
                            controller = controller,
                            meta = meta,
                            onClose = { controller.dispatch(CoreCommand.ToggleDetails) },
                        )
                    }
                }
                meta.menu?.let { menu ->
                    ActionSheet(
                        controller = controller,
                        menu = menu,
                        onDismiss = { controller.dispatch(CoreCommand.CloseTableMenu) },
                    )
                }
                if (columnsOpen) {
                    ColumnsSheet(controller, meta) { columnsOpen = false }
                }
                if (meta.tokenMenuOpen) {
                    TokenSheet(
                        controller = controller,
                        meta = meta,
                        onDismiss = { controller.dispatch(CoreCommand.CloseTokenMenu) },
                    )
                }
                meta.dialog?.let { dialog ->
                    val danger = dialog.kind == "delete_token"
                    GfsConfirmDialog(
                        title = if (danger) "删除 Token" else "同步选中的 Fork",
                        message = if (danger) {
                            "确定删除「${dialog.tokenName.orEmpty()}」？此操作无法撤销。"
                        } else {
                            "确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。"
                        },
                        confirmText = if (danger) "删除" else "开始同步",
                        danger = danger,
                        onConfirm = { controller.dispatch(CoreCommand.ConfirmDialog) },
                        onDismiss = { controller.dispatch(CoreCommand.CloseDialog) },
                    )
                }
                meta.toast?.let { toast ->
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .windowInsetsPadding(WindowInsets.navigationBars)
                            .padding(
                                start = 16.dp,
                                end = 16.dp,
                                bottom = if (wide) 72.dp else barBottomPad + 122.dp,
                            ),
                    ) {
                        GfsToast(toast = toast)
                    }
                }
            }
        }
    }
}

@Composable
private fun PagePager(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    uiPrefs: UiPrefs,
    onUiPrefsChange: (UiPrefs) -> Unit,
    pagerState: androidx.compose.foundation.pager.PagerState,
    searchFocus: FocusRequester,
    bottomPadding: androidx.compose.ui.unit.Dp,
    settingsBottomPadding: androidx.compose.ui.unit.Dp,
    pageActions: @Composable RowScope.() -> Unit,
    onOpenColumns: () -> Unit,
    onSettingsSubpageChange: (Boolean) -> Unit,
    userScrollEnabled: Boolean,
    modifier: Modifier = Modifier,
) {
    HorizontalPager(
        state = pagerState,
        modifier = modifier,
        verticalAlignment = Alignment.Top,
        beyondViewportPageCount = MobilePages.size,
        userScrollEnabled = userScrollEnabled,
        key = { MobilePages[it].key },
    ) { page ->
        when (MobilePages[page].key) {
            "tokens" -> TokensPage(
                controller = controller,
                meta = meta,
                bottomPadding = bottomPadding,
                actions = pageActions,
            )

            "settings" -> SettingsPage(
                controller = controller,
                meta = meta,
                uiPrefs = uiPrefs,
                onUiPrefsChange = onUiPrefsChange,
                bottomPadding = settingsBottomPadding,
                actions = pageActions,
                onSubpageChange = onSettingsSubpageChange,
            )

            else -> ReposPage(
                controller = controller,
                meta = meta,
                rows = rows,
                searchFocus = searchFocus,
                bottomPadding = bottomPadding,
                onOpenColumns = onOpenColumns,
                actions = pageActions,
            )
        }
    }
}

@Composable
private fun TokenPill(meta: MetaSnapshot, onClick: () -> Unit) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    Button(
        onClick = onClick,
        modifier = Modifier.height(44.dp),
        minWidth = 0.dp,
        minHeight = 44.dp,
        cornerRadius = 22.dp,
        colors = ButtonDefaults.buttonColors(
            color = colors.surfaceContainer.copy(alpha = 0.92f),
            contentColor = colors.onSurface,
        ),
        insideMargin = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            GfsDot(if (meta.activeTokenName != null) palette.success else colors.onSurfaceVariantActions, 7.dp)
            Text(
                text = meta.activeTokenName ?: "未选择 Token",
                style = MiuixTheme.textStyles.footnote1,
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.widthIn(max = 92.dp),
            )
            GfsIcon("callout-menu", 16.dp, colors.onSurfaceVariantSummary)
        }
    }
}

@Composable
private fun StatusCapsule(meta: MetaSnapshot, modifier: Modifier = Modifier) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    Card(
        modifier = modifier.fillMaxWidth(),
        cornerRadius = 22.dp,
        insideMargin = PaddingValues(0.dp),
        colors = CardDefaults.defaultColors(color = colors.surfaceContainer.copy(alpha = 0.96f)),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(44.dp).padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            GfsDot(if (meta.activeTokenName != null) palette.success else colors.onSurfaceVariantActions, 7.dp)
            Text(
                text = meta.activeTokenName ?: "未选择 Token",
                style = MiuixTheme.textStyles.footnote1,
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.widthIn(max = 92.dp),
            )
            Text(
                text = "${meta.repoCount} 仓库 · ${meta.forkCount} Fork",
                style = MiuixTheme.textStyles.footnote2,
                color = colors.onSurfaceVariantSummary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            val progress = meta.progress
            if (progress != null) {
                GfsSpinner(size = 14.dp, color = colors.primary)
                Text(
                    text = "${progress.done}/${progress.total}",
                    style = MiuixTheme.textStyles.footnote2,
                    color = colors.primary,
                    maxLines = 1,
                )
            } else {
                Text(
                    text = "已选 ${meta.selectedCount}",
                    style = MiuixTheme.textStyles.footnote2,
                    color = if (meta.selectedCount > 0) colors.primary else colors.onSurfaceVariantSummary,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
private fun ActionSheet(
    controller: AppController,
    menu: MenuDto,
    onDismiss: () -> Unit,
) {
    val colors = MiuixTheme.colorScheme
    val sub = menu.openSub != null
    val items = if (sub) menu.subItems else menu.items
    GfsBottomSheet(
        onDismissRequest = onDismiss,
        title = if (sub) "复制" else menu.heading,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 480.dp)
                .verticalScroll(rememberScrollState()),
        ) {
            if (sub) {
                BasicComponent(
                    title = "返回",
                    startAction = { GfsIcon("chevron-left", 20.dp, colors.onSurfaceVariantSummary) },
                    onClick = { controller.dispatch(CoreCommand.MenuBack) },
                )
            }
            items.forEachIndexed { index, item ->
                if (item.separator) {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 4.dp)
                            .height(1.dp)
                            .background(colors.dividerLine),
                    )
                } else {
                    MenuRow(item, index, sub) {
                        controller.dispatch(CoreCommand.MenuClick(index, sub))
                    }
                }
            }
        }
    }
}

@Composable
private fun MenuRow(item: MenuItemDto, index: Int, sub: Boolean, onClick: () -> Unit) {
    val colors = MiuixTheme.colorScheme
    val destructive = item.label.contains("删除") || item.label.contains("移除")
    val titleColor = if (destructive && !item.disabled) colors.error else colors.onSurface
    val glyph = if (item.checked) "check" else item.icon?.removeSuffix(".svg")
    BasicComponent(
        title = item.label,
        titleColor = BasicComponentColors(
            color = titleColor,
            disabledColor = colors.disabledOnSurface,
        ),
        startAction = if (glyph != null) {
            {
                GfsIcon(
                    glyph,
                    20.dp,
                    if (item.checked) colors.primary else if (item.disabled) colors.onSurfaceVariantActions else titleColor,
                )
            }
        } else null,
        endActions = {
            if (item.hint != null) {
                Text(
                    text = item.hint,
                    style = MiuixTheme.textStyles.footnote2,
                    color = colors.onSurfaceVariantActions,
                    maxLines = 1,
                )
            }
            if (item.hasChildren) {
                GfsIcon("chevron-right", 16.dp, colors.onSurfaceVariantActions)
            }
        },
        enabled = !item.disabled,
        onClick = onClick,
    )
}

@Composable
private fun TokenSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onDismiss: () -> Unit,
) {
    val colors = MiuixTheme.colorScheme
    GfsBottomSheet(
        onDismissRequest = onDismiss,
        title = "选择 Token",
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 360.dp)
                .verticalScroll(rememberScrollState()),
        ) {
            if (meta.tokens.isEmpty()) {
                Text(
                    text = "还没有保存任何 Token",
                    style = MiuixTheme.textStyles.body2,
                    color = colors.onSurfaceVariantSummary,
                    modifier = Modifier.padding(vertical = 12.dp),
                )
            } else {
                meta.tokens.forEach { token ->
                    TokenOptionRow(token) {
                        controller.dispatch(CoreCommand.ActivateToken(token.id))
                    }
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        GfsButton(
            text = "管理令牌",
            icon = "key-round",
            tone = GfsButtonTone.Secondary,
            modifier = Modifier.fillMaxWidth(),
            onClick = {
                controller.dispatch(CoreCommand.CloseTokenMenu)
                controller.dispatch(CoreCommand.SetPage("tokens"))
            },
        )
    }
}

@Composable
private fun TokenOptionRow(token: TokenDto, onClick: () -> Unit) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    BasicComponent(
        title = token.name,
        titleColor = BasicComponentColors(
            color = if (token.active) colors.primary else colors.onSurface,
            disabledColor = colors.disabledOnSurface,
        ),
        startAction = {
            GfsDot(if (token.active) palette.success else colors.onSurfaceVariantActions, 8.dp)
        },
        endActions = {
            if (token.active) {
                GfsIcon("check", 17.dp, colors.primary)
            }
        },
        onClick = onClick,
    )
}

private fun applyEffect(
    effect: EffectDto,
    searchFocus: FocusRequester,
) {
    when (effect.kind) {
        "open_url" -> openUrl(effect.text)
        "copy_text" -> copyToClipboard(effect.text)
        "focus_search" -> {
            try {
                searchFocus.requestFocus()
            } catch (_: Throwable) {
                // 搜索框尚未挂载（例如在令牌页触发）时忽略。
            }
        }
    }
}
