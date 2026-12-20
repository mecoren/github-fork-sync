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
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.theme.gfsIconVector
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsConfirmDialog
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsSheet
import ai.githubforksync.mobile.ui.components.GfsSheetActionRow
import ai.githubforksync.mobile.ui.components.GfsSheetHeader
import ai.githubforksync.mobile.ui.components.GfsToast
import ai.githubforksync.mobile.ui.pages.ColumnsSheet
import ai.githubforksync.mobile.ui.pages.DetailSheet
import ai.githubforksync.mobile.ui.pages.DetailSideOverlay
import ai.githubforksync.mobile.ui.pages.ReposPage
import ai.githubforksync.mobile.ui.pages.SettingsPage
import ai.githubforksync.mobile.ui.pages.TokensPage
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.FloatingNavigationBar
import top.yukonga.miuix.kmp.basic.FloatingNavigationBarItem
import top.yukonga.miuix.kmp.basic.NavigationRail
import top.yukonga.miuix.kmp.basic.NavigationRailItem
import top.yukonga.miuix.kmp.basic.Scaffold

private data class MobilePage(val key: String, val label: String, val icon: String)

private val MobilePages = listOf(
    MobilePage("repos", "仓库", "git-fork"),
    MobilePage("tokens", "令牌", "key-round"),
    MobilePage("settings", "设置", "settings"),
)

/** 手机（<600dp）底栏 + 单列；平板（≥600dp）左侧 NavigationRail + 单列内容。 */
@Composable
fun MobileShell(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
) {
    val palette = LocalGfsTheme.current.palette
    val searchFocus = remember { FocusRequester() }
    var searchFocused by remember { mutableStateOf(false) }
    var columnsOpen by remember { mutableStateOf(false) }

    LaunchedEffect(controller) {
        controller.effects.collect { effect ->
            applyEffect(effect, searchFocus) { searchFocused = true }
        }
    }

    val detailOpen = meta.detailsShown && meta.detail != null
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

    BoxWithConstraints(Modifier.fillMaxSize().background(palette.background)) {
        val wide = maxWidth >= 600.dp
        val panelWidth = (maxWidth * 0.42f).coerceIn(300.dp, 560.dp)
        val pageBottomPadding = if (wide) 84.dp else 146.dp
        val page = MobilePages.firstOrNull { it.key == meta.page } ?: MobilePages.first()

        LaunchedEffect(maxWidth) {
            delay(16)
            controller.setViewportWidth(maxWidth.value.toDouble())
        }

        Scaffold(
            modifier = Modifier.fillMaxSize(),
            containerColor = palette.background,
            contentWindowInsets = WindowInsets(0, 0, 0, 0),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(
                        WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Top),
                    ),
            ) {
                if (wide) {
                    NavigationRail(
                        color = palette.background,
                        showDivider = true,
                        defaultWindowInsetsPadding = false,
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
                        MobilePages.forEach { item ->
                            NavigationRailItem(
                                selected = meta.page == item.key,
                                onClick = { controller.dispatch(CoreCommand.SetPage(item.key)) },
                                icon = remember(item.icon) { gfsIconVector(item.icon) },
                                label = item.label,
                            )
                        }
                    }
                }
                Column(Modifier.weight(1f).fillMaxHeight()) {
                    MobileTopBar(
                        meta = meta,
                        pageTitle = page.label,
                        onToken = {
                            if (meta.tokens.isEmpty()) {
                                controller.dispatch(CoreCommand.SetPage("tokens"))
                            } else {
                                controller.dispatch(CoreCommand.ToggleTokenMenu)
                            }
                        },
                        onTheme = {
                            val next = if (meta.theme == "dark") "light" else "dark"
                            controller.dispatch(CoreCommand.SetTheme(next))
                        },
                    )
                    AnimatedContent(
                        targetState = meta.page,
                        transitionSpec = {
                            (
                                fadeIn(tween(180)) +
                                    slideInVertically(tween(180)) { height -> height / 24 }
                                ) togetherWith fadeOut(tween(120))
                        },
                        label = "mobile-page",
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                    ) { current ->
                        when (current) {
                            "tokens" -> TokensPage(controller, meta, pageBottomPadding)
                            "settings" -> SettingsPage(controller, meta, pageBottomPadding)
                            else -> ReposPage(
                                controller = controller,
                                meta = meta,
                                rows = rows,
                                searchFocus = searchFocus,
                                onSearchFocus = { searchFocused = it },
                                bottomPadding = pageBottomPadding,
                                onOpenColumns = { columnsOpen = true },
                            )
                        }
                    }
                }
            }
        }

        if (wide) {
            StatusCapsule(
                meta = meta,
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .windowInsetsPadding(WindowInsets.navigationBars)
                    .padding(start = 16.dp, end = 16.dp, bottom = 14.dp),
            )
        } else {
            Box(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    ),
            ) {
                FloatingNavigationBar(
                    modifier = Modifier.padding(bottom = 2.dp),
                    color = palette.card.copy(alpha = 0.97f),
                    shadowElevation = 2.dp,
                ) {
                    MobilePages.forEach { item ->
                        val selected = meta.page == item.key
                        FloatingNavigationBarItem(
                            selected = selected,
                            onClick = { controller.dispatch(CoreCommand.SetPage(item.key)) },
                            icon = remember(item.icon) { gfsIconVector(item.icon) },
                            label = item.label,
                        )
                    }
                }
            }
            StatusCapsule(
                meta = meta,
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .windowInsetsPadding(WindowInsets.navigationBars)
                    .padding(start = 16.dp, end = 16.dp, bottom = 82.dp),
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
                    .padding(start = 16.dp, end = 16.dp, bottom = if (wide) 18.dp else 86.dp),
            ) {
                GfsToast(toast = toast)
            }
        }
    }
}

@Composable
private fun MobileTopBar(
    meta: MetaSnapshot,
    pageTitle: String,
    onToken: () -> Unit,
    onTheme: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Box(
        modifier = Modifier.fillMaxWidth().height(56.dp).background(palette.background).padding(horizontal = 6.dp),
    ) {
        Row(
            modifier = Modifier
                .align(Alignment.CenterStart)
                .clip(RoundedCornerShape(18.dp))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onToken,
                )
                .padding(horizontal = 8.dp, vertical = 9.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            GfsDot(if (meta.activeTokenName != null) palette.success else palette.faint, 7.dp)
            BasicText(
                text = meta.activeTokenName ?: "未选择 Token",
                style = type.style(12.5f, palette.muted),
                modifier = Modifier.widthIn(max = 96.dp),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            GfsIcon("chevron-down", 13.dp, palette.faint)
        }
        BasicText(
            text = pageTitle,
            style = type.display(18f, palette.ink, weight = FontWeight.SemiBold),
            modifier = Modifier.align(Alignment.Center),
            maxLines = 1,
        )
        GfsIconButton(
            icon = if (meta.theme == "dark") "sun" else "moon",
            contentDescription = if (meta.theme == "dark") "切换到亮色主题" else "切换到暗色主题",
            size = 44.dp,
            iconSize = 19.dp,
            tint = palette.ink,
            modifier = Modifier.align(Alignment.CenterEnd),
            onClick = onTheme,
        )
    }
}

@Composable
private fun StatusCapsule(meta: MetaSnapshot, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    GfsCard(
        modifier = modifier
            .fillMaxWidth()
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = {},
            ),
        shape = RoundedCornerShape(22.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(44.dp).padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(7.dp),
        ) {
            GfsDot(if (meta.activeTokenName != null) palette.success else palette.faint, 7.dp)
            BasicText(
                text = meta.activeTokenName ?: "未选择 Token",
                style = type.style(12.5f, palette.ink, weight = FontWeight.Medium),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.widthIn(max = 92.dp),
            )
            BasicText(
                text = "${meta.repoCount} 仓库 · ${meta.forkCount} Fork",
                style = type.style(12f, palette.muted),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            val progress = meta.progress
            if (progress != null) {
                GfsSpinner(size = 14.dp, color = palette.accent)
                BasicText(
                    text = "${progress.done}/${progress.total}",
                    style = type.style(12f, palette.accent, weight = FontWeight.Medium),
                    maxLines = 1,
                )
            } else {
                BasicText(
                    text = "已选 ${meta.selectedCount}",
                    style = type.style(12f, if (meta.selectedCount > 0) palette.accent else palette.muted),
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
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val sub = menu.openSub != null
    val items = if (sub) menu.subItems else menu.items
    GfsSheet(onDismiss = onDismiss) {
        GfsSheetHeader(
            title = if (sub) "复制" else menu.heading,
            subtitle = if (sub) "选择复制格式" else null,
            onClose = onDismiss,
            modifier = Modifier.padding(horizontal = 8.dp),
        )
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 480.dp)
                .verticalScroll(rememberScrollState()),
        ) {
            if (sub) {
                GfsSheetActionRow(
                    label = "返回",
                    icon = "chevron-left",
                    onClick = { controller.dispatch(CoreCommand.MenuBack) },
                )
            }
            items.forEachIndexed { index, item ->
                if (item.separator) {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 20.dp, vertical = 4.dp)
                            .height(1.dp)
                            .background(palette.stroke),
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
    val destructive = item.label.contains("删除") || item.label.contains("移除")
    GfsSheetActionRow(
        label = item.label,
        icon = if (item.checked) null else item.icon,
        hint = item.hint,
        checked = item.checked,
        hasChildren = item.hasChildren,
        enabled = !item.disabled,
        destructive = destructive && !item.disabled,
        onClick = onClick,
    )
}

@Composable
private fun TokenSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onDismiss: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    GfsSheet(onDismiss = onDismiss) {
        GfsSheetHeader(
            title = "选择 Token",
            subtitle = "点击切换当前 Token",
            onClose = onDismiss,
            modifier = Modifier.padding(horizontal = 8.dp),
        )
        if (meta.tokens.isEmpty()) {
            BasicText(
                text = "还没有保存任何 Token",
                style = type.style(13f, palette.muted),
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 12.dp),
            )
        } else {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 360.dp)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 12.dp),
            ) {
                meta.tokens.forEach { token ->
                    TokenOptionRow(token) {
                        controller.dispatch(CoreCommand.ActivateToken(token.id))
                    }
                }
            }
        }
        GfsButton(
            text = "管理令牌",
            icon = "key-round",
            tone = GfsButtonTone.Secondary,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            onClick = {
                controller.dispatch(CoreCommand.CloseTokenMenu)
                controller.dispatch(CoreCommand.SetPage("tokens"))
            },
        )
    }
}

@Composable
private fun TokenOptionRow(token: TokenDto, onClick: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(52.dp)
            .clip(RoundedCornerShape(12.dp))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GfsDot(if (token.active) palette.success else palette.faint, 8.dp)
        BasicText(
            text = token.name,
            style = type.style(
                15f,
                if (token.active) palette.accent else palette.ink,
                weight = if (token.active) FontWeight.SemiBold else FontWeight.Normal,
            ),
            modifier = Modifier.weight(1f),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (token.active) {
            GfsIcon("check", 17.dp, palette.accent, strokeWidth = 2.5f)
        }
    }
}

private fun applyEffect(
    effect: EffectDto,
    searchFocus: FocusRequester,
    markSearchFocused: () -> Unit,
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
            markSearchFocused()
        }
    }
}
