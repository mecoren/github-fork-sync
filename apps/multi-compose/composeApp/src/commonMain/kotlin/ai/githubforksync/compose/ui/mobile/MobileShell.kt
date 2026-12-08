package ai.githubforksync.compose.ui.mobile

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.EffectDto
import ai.githubforksync.compose.core.MenuDto
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.RowsSnapshot
import ai.githubforksync.compose.layout.GfsLayoutClass
import ai.githubforksync.compose.layout.gfsLayoutClass
import ai.githubforksync.compose.platform.copyToClipboard
import ai.githubforksync.compose.platform.PlatformBackHandler
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsSpinner
import ai.githubforksync.compose.ui.components.GfsToast
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text as SaltText
import kotlinx.coroutines.delay

private data class MobilePage(val key: String, val label: String, val icon: String)

private val MobilePages = listOf(
    MobilePage("repos", "仓库", "git-fork"),
    MobilePage("tokens", "令牌", "key-round"),
    MobilePage("settings", "设置", "settings"),
)

@Composable
fun MobileShell(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
) {
    val palette = LocalGfsTheme.current.palette
    val searchFocus = remember { FocusRequester() }
    var searchFocused by remember { mutableStateOf(false) }

    LaunchedEffect(controller) {
        controller.effects.collect { effect -> applyEffect(effect, searchFocus) { searchFocused = true } }
    }

    BoxWithConstraints(
        Modifier
            .fillMaxSize()
            .background(SaltTheme.colors.subBackground)
            // 横屏/刘海屏的左右安全区；顶部沿用状态栏高度，底部由导航栏单独处理。
            .windowInsetsPadding(
                WindowInsets.safeDrawing.only(
                    WindowInsetsSides.Horizontal + WindowInsetsSides.Top,
                ),
            ),
    ) {
        val windowWidth = maxWidth
        LaunchedEffect(maxWidth) {
            delay(16)
            controller.setViewportWidth(maxWidth.value.toDouble())
        }
        val layoutClass = gfsLayoutClass(maxWidth.value)
        val wide = layoutClass != GfsLayoutClass.Compact
        Column(Modifier.fillMaxSize()) {
            MobileTopBar(
                meta = meta,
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
            Row(Modifier.weight(1f).fillMaxWidth()) {
                if (wide) {
                    MobileRail(
                        meta = meta,
                        onPage = { controller.dispatch(CoreCommand.SetPage(it)) },
                    )
                }
                Column(Modifier.weight(1f).fillMaxSize()) {
                    Box(Modifier.weight(1f).fillMaxWidth()) {
                        when (meta.page) {
                            "tokens" -> MobileTokensPage(controller, meta)
                            "settings" -> MobileSettingsPage(controller, meta)
                            else -> MobileReposPage(
                                controller = controller,
                                meta = meta,
                                rows = rows,
                                searchFocus = searchFocus,
                                onSearchFocus = { searchFocused = it },
                            )
                        }
                    }
                    MobileStatusBar(meta)
                }
            }
            if (!wide) {
                MobileBottomNav(
                    meta = meta,
                    onPage = { controller.dispatch(CoreCommand.SetPage(it)) },
                )
            }
        }

        PlatformBackHandler(
            enabled = meta.dialog != null || meta.menu != null || meta.tokenMenuOpen,
        ) {
            when {
                meta.dialog != null -> controller.dispatch(CoreCommand.CloseDialog)
                meta.menu != null -> controller.dispatch(CoreCommand.CloseTableMenu)
                meta.tokenMenuOpen -> controller.dispatch(CoreCommand.CloseTokenMenu)
            }
        }
        TokenSheet(controller, meta)
        ActionSheet(controller, meta)
        MobileDialog(controller, meta)
        meta.toast?.let { toast ->
            Box(
                Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .windowInsetsPadding(WindowInsets.navigationBars)
                    .padding(start = 16.dp, end = 16.dp, bottom = if (wide) 12.dp else 72.dp),
            ) {
                GfsToast(toast = toast, width = windowWidth - 32.dp)
            }
        }
    }
}

@Composable
private fun MobileTopBar(meta: MetaSnapshot, onToken: () -> Unit, onTheme: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier.fillMaxWidth().height(56.dp).padding(start = 16.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GfsIcon("git-fork", 24.dp, SaltTheme.colors.highlight)
        SaltText(
            text = "GitHub Fork 同步",
            style = SaltTheme.textStyles.largeTitle.copy(fontSize = 18.sp),
            maxLines = 1,
        )
        Row(
            modifier = Modifier
                .weight(1f)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onToken,
                )
                .pointerHoverIcon(PointerIcon.Hand),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicText(
                text = meta.activeTokenName ?: "未选择 Token",
                style = type.style(12f, palette.muted),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            GfsIcon("chevron-down", 12.dp, palette.faint)
        }
        MobileIconButton(
            icon = if (meta.theme == "dark") "sun" else "moon",
            onClick = onTheme,
        )
    }
}

@Composable
private fun MobileIconButton(icon: String, onClick: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    Box(
        modifier = Modifier
            .size(44.dp)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .pointerHoverIcon(PointerIcon.Hand),
        contentAlignment = Alignment.Center,
    ) {
        GfsIcon(icon, 16.dp, palette.ink)
    }
}

@Composable
private fun MobileRail(meta: MetaSnapshot, onPage: (String) -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = Modifier
            .width(76.dp)
            .fillMaxSize()
            .background(palette.background)
            .padding(vertical = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        MobilePages.forEach { page ->
            val selected = meta.page == page.key
            Column(
                modifier = Modifier
                    .width(76.dp)
                    .height(56.dp)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) { onPage(page.key) },
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                GfsIcon(page.icon, 20.dp, if (selected) palette.ink else palette.muted)
                Spacer(Modifier.height(3.dp))
                BasicText(
                    text = page.label,
                    style = type.style(11f, if (selected) palette.ink else palette.muted),
                )
                if (selected) {
                    Box(Modifier.height(2.dp))
                }
            }
        }
        Spacer(Modifier.weight(1f))
        GfsDot(
            color = if (meta.activeTokenName != null) palette.success else palette.faint,
            size = 7f,
        )
    }
}

@Composable
private fun MobileBottomNav(meta: MetaSnapshot, onPage: (String) -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val index = MobilePages.indexOfFirst { it.key == meta.page }.coerceAtLeast(0)
    BoxWithConstraints(
        Modifier
            .fillMaxWidth()
            .background(SaltTheme.colors.subBackground)
            .border(1.dp, SaltTheme.colors.stroke, RoundedCornerShape(0.dp))
            .windowInsetsPadding(WindowInsets.navigationBars),
    ) {
        val itemWidth = maxWidth / 3
        val indicatorLeft by animateDpAsState(
            targetValue = itemWidth * index + itemWidth / 2 - 8.dp,
            animationSpec = tween(GfsMotion.NAV_INDICATOR_MS, easing = GfsMotion.easeMove),
            label = "mobile-nav-indicator",
        )
        Box(Modifier.fillMaxWidth().height(60.dp)) {
            Box(
                Modifier
                    .offset(x = indicatorLeft)
                    .width(16.dp)
                    .height(3.dp)
                    .background(palette.accent, RoundedCornerShape(2.dp)),
            )
            Row(Modifier.fillMaxWidth().height(60.dp)) {
                MobilePages.forEach { page ->
                    val selected = meta.page == page.key
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .height(60.dp)
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                            ) { onPage(page.key) },
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.Center,
                    ) {
                        Spacer(Modifier.height(8.dp))
                        GfsIcon(page.icon, 20.dp, if (selected) palette.accent else palette.faint)
                        Spacer(Modifier.height(4.dp))
                        BasicText(
                            text = page.label,
                            style = type.style(11f, if (selected) palette.ink else palette.muted),
                        )
                    }
                }
            }
        }
    }
}

@Composable
internal fun MobileStatusBar(meta: MetaSnapshot) {
    val colors = SaltTheme.colors
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 6.dp)
            .height(48.dp)
            .shadow(8.dp, RoundedCornerShape(16.dp))
            .background(colors.subBackground, RoundedCornerShape(16.dp))
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        GfsDot(
            color = if (meta.activeTokenName != null) colors.success else colors.subText,
            size = 7f,
        )
        Column {
            SaltText(
                text = meta.activeTokenName ?: "未选择 Token",
                style = SaltTheme.textStyles.main.copy(
                    fontSize = 13.sp,
                    fontWeight = androidx.compose.ui.text.font.FontWeight.SemiBold,
                ),
                maxLines = 1,
            )
            SaltText(
                text = "${meta.repoCount} 仓库 · ${meta.forkCount} Fork",
                style = SaltTheme.textStyles.sub,
                maxLines = 1,
            )
        }
        Spacer(Modifier.weight(1f))
        if (meta.progress != null) {
            GfsSpinner(14.dp, colors.highlight)
            SaltText(
                text = "${meta.progress.done}/${meta.progress.total}",
                style = SaltTheme.textStyles.sub,
            )
        }
        SaltText(
            text = "已选 ${meta.selectedIds.size}",
            style = SaltTheme.textStyles.sub,
        )
    }
}

@Composable
private fun TokenSheet(controller: AppController, meta: MetaSnapshot) {
    if (!meta.tokenMenuOpen || meta.tokens.isEmpty()) return
    MobileSheet(onDismiss = { controller.dispatch(CoreCommand.CloseTokenMenu) }) {
        BasicText(
            text = "选择 Token",
            style = LocalGfsType.current.style(15f, LocalGfsTheme.current.palette.ink),
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
        )
        meta.tokens.forEach { token ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) { controller.dispatch(CoreCommand.ActivateToken(token.id)) }
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GfsDot(
                    color = if (token.active) LocalGfsTheme.current.palette.success
                    else LocalGfsTheme.current.palette.faint,
                    size = 8f,
                )
                BasicText(
                    text = token.name,
                    style = LocalGfsType.current.style(
                        13f,
                        if (token.active) LocalGfsTheme.current.palette.accent
                        else LocalGfsTheme.current.palette.ink,
                    ),
                    modifier = Modifier.weight(1f),
                )
                if (token.active) {
                    GfsIcon("check", 14.dp, LocalGfsTheme.current.palette.accent)
                }
            }
        }
        GfsButton(
            text = "管理令牌",
            tone = GfsTone.Plain,
            icon = "key-round",
            modifier = Modifier.padding(12.dp).fillMaxWidth(),
            onClick = {
                controller.dispatch(CoreCommand.CloseTokenMenu)
                controller.dispatch(CoreCommand.SetPage("tokens"))
            },
        )
    }
}

@Composable
private fun ActionSheet(controller: AppController, meta: MetaSnapshot) {
    val menu = meta.menu ?: return
    MobileSheet(onDismiss = { controller.dispatch(CoreCommand.CloseTableMenu) }) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicText(
                text = menu.heading,
                style = LocalGfsType.current.style(15f, LocalGfsTheme.current.palette.ink),
                modifier = Modifier.weight(1f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (menu.openSub != null) {
                BasicText(
                    text = "返回",
                    style = LocalGfsType.current.style(13f, LocalGfsTheme.current.palette.accent),
                    modifier = Modifier
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { controller.dispatch(CoreCommand.MenuBack) }
                        .padding(8.dp),
                )
            }
        }
        val items = if (menu.openSub != null) menu.subItems else menu.items
        Column(Modifier.fillMaxWidth().heightIn(max = 420.dp).verticalScroll(rememberScrollState())) {
            items.forEachIndexed { index, item ->
                if (item.separator) {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .padding(vertical = 4.dp)
                            .height(1.dp)
                            .background(LocalGfsTheme.current.palette.stroke),
                    )
                } else {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(48.dp)
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                                enabled = !item.disabled,
                            ) {
                                controller.dispatch(
                                    CoreCommand.MenuClick(index, menu.openSub != null),
                                )
                            }
                            .padding(horizontal = 16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        val glyph = if (item.checked) {
                            "check"
                        } else {
                            item.icon?.removeSuffix(".svg")
                        }
                        val color = if (item.disabled) {
                            LocalGfsTheme.current.palette.faint
                        } else {
                            LocalGfsTheme.current.palette.ink
                        }
                        Box(Modifier.width(20.dp), contentAlignment = Alignment.Center) {
                            if (glyph != null) {
                                GfsIcon(glyph, 18.dp, color)
                            }
                        }
                        BasicText(
                            text = item.label,
                            style = LocalGfsType.current.style(14f, color),
                            modifier = Modifier.weight(1f),
                        )
                        if (item.hint != null) {
                            BasicText(
                                text = item.hint,
                                style = LocalGfsType.current.style(12f, LocalGfsTheme.current.palette.faint),
                            )
                        }
                        if (item.hasChildren) {
                            GfsIcon("chevron-right", 14.dp, LocalGfsTheme.current.palette.faint)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MobileDialog(controller: AppController, meta: MetaSnapshot) {
    val dialog = meta.dialog ?: return
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val danger = dialog.kind == "delete_token"
    val title = if (danger) "删除 Token" else "同步选中的 Fork"
    val body = if (danger) {
        "确定删除「${dialog.tokenName.orEmpty()}」？此操作无法撤销。"
    } else {
        "确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；" +
            "如果 Fork 有本地改动，可能产生合并提交或冲突。"
    }
    Box(
        Modifier
            .fillMaxSize()
            .background(Color(0x47000000))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
            ) {},
        contentAlignment = Alignment.Center,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 24.dp)
                .background(palette.flyout.copy(alpha = 1f), RoundedCornerShape(8.dp))
                .border(1.dp, palette.stroke, RoundedCornerShape(8.dp))
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                GfsIcon(
                    name = if (danger) "triangle-alert" else "git-fork",
                    size = 20.dp,
                    color = if (danger) palette.danger else palette.accent,
                )
                BasicText(title, style = type.style(15f, palette.ink))
            }
            BasicText(body, style = type.style(12.5f, palette.ink, lineHeight = 1.6f))
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
            ) {
                GfsButton("取消", GfsTone.Plain, onClick = {
                    controller.dispatch(CoreCommand.CloseDialog)
                })
                GfsButton(
                    if (danger) "删除" else "开始同步",
                    if (danger) GfsTone.Danger else GfsTone.Accent,
                    onClick = { controller.dispatch(CoreCommand.ConfirmDialog) },
                )
            }
        }
    }
}

@Composable
internal fun MobileSheet(onDismiss: () -> Unit, content: @Composable () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val offset = remember { Animatable(1f) }
    // 拖拽阈值按 dp 换算，避免高密度设备上 80 个物理像素只有约 27dp。
    val dismissThreshold = with(LocalDensity.current) { 80.dp.toPx() }
    LaunchedEffect(Unit) {
        offset.animateTo(0f, tween(220, easing = GfsMotion.easeMove))
    }
    Box(
        Modifier
            .fillMaxSize()
            .background(Color(0x33000000))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onDismiss,
            ),
        contentAlignment = Alignment.BottomCenter,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .graphicsLayer { translationY = offset.value * size.height }
                .background(
                    SaltTheme.colors.background,
                    RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp),
                )
                .border(
                    1.dp,
                    SaltTheme.colors.stroke,
                    RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp),
                )
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {}
                .windowInsetsPadding(WindowInsets.navigationBars),
        ) {
            var drag by remember { mutableFloatStateOf(0f) }
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(24.dp)
                    .pointerInput(Unit) {
                        detectVerticalDragGestures(
                            onVerticalDrag = { change, amount ->
                                change.consume()
                                drag += amount
                            },
                            onDragEnd = {
                                if (drag > dismissThreshold) onDismiss()
                                drag = 0f
                            },
                            onDragCancel = { drag = 0f },
                        )
                    },
                contentAlignment = Alignment.Center,
            ) {
                Box(
                    Modifier.width(36.dp).height(4.dp)
                        .background(palette.strokeStrong, RoundedCornerShape(2.dp)),
                )
            }
            content()
            Spacer(Modifier.height(8.dp))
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
            searchFocus.requestFocus()
            markSearchFocused()
        }
    }
}
