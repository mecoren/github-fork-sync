@file:OptIn(com.moriafly.salt.ui.UnstableSaltUiApi::class)

package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MenuDto
import ai.githubforksync.compose.core.MenuItemDto
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.moriafly.salt.ui.Button as SaltButton
import com.moriafly.salt.ui.ButtonAppearance
import com.moriafly.salt.ui.ButtonIntent
import com.moriafly.salt.ui.ControlSize
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text as SaltText
import com.moriafly.salt.ui.dialog.BasicDialog
import com.moriafly.salt.ui.dialog.DialogTitle
import kotlin.math.roundToInt

@Composable
fun TableMenuOverlay(
    controller: AppController,
    meta: MetaSnapshot,
) {
    val menu = meta.menu ?: return
    val density = LocalDensity.current
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val windowWidth = maxWidth
        val windowHeight = maxHeight
        val panelHeight = menuHeight(menu)
        val x = menu.x.dp.coerceIn(4.dp, (windowWidth - GfsMetrics.MENU_WIDTH.dp - 4.dp).coerceAtLeast(4.dp))
        val y = menu.y.dp.coerceIn(4.dp, (windowHeight - panelHeight - 4.dp).coerceAtLeast(4.dp))

        Box(
            Modifier
                .fillMaxSize()
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) { controller.dispatch(CoreCommand.CloseTableMenu) },
        )

        MenuPanel(
            menu = menu,
            x = x,
            y = y,
            controller = controller,
        )

        val sub = menu.openSub
        if (sub != null && menu.subItems.isNotEmpty()) {
            val subX = if (x + GfsMetrics.MENU_WIDTH.dp * 2 + 12.dp > windowWidth) {
                (x - GfsMetrics.MENU_WIDTH.dp - 4.dp).coerceAtLeast(4.dp)
            } else {
                x + GfsMetrics.MENU_WIDTH.dp + 4.dp
            }
            val subY = (y + itemTop(menu.items, sub)).coerceIn(
                4.dp,
                (windowHeight - menuHeight(menu.subItems) - 4.dp).coerceAtLeast(4.dp),
            )
            MenuPanel(
                menu = menu.copy(items = menu.subItems, subItems = emptyList(), openSub = null),
                x = subX,
                y = subY,
                controller = controller,
                sub = true,
            )
        }
    }
}

@Composable
private fun MenuPanel(
    menu: MenuDto,
    x: Dp,
    y: Dp,
    controller: AppController,
    sub: Boolean = false,
) {
    val palette = LocalGfsTheme.current.palette
    val density = LocalDensity.current
    Column(
        modifier = Modifier
            .offset { IntOffset(with(density) { x.toPx() }.roundToInt(), with(density) { y.toPx() }.roundToInt()) }
            .width(GfsMetrics.MENU_WIDTH.dp)
            .shadow(12.dp, SaltTheme.shapes.large)
            .background(palette.flyout.copy(alpha = 1f), SaltTheme.shapes.large)
            .border(1.dp, palette.strokeStrong, SaltTheme.shapes.large)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
            ) {}
            .padding(GfsMetrics.MENU_PADDING.dp),
    ) {
        menu.items.forEachIndexed { index, item ->
            if (item.separator) {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .padding(vertical = 4.dp)
                        .height(1.dp)
                        .background(palette.stroke),
                )
            } else {
                MenuRow(
                    item = item,
                    index = index,
                    sub = sub,
                    controller = controller,
                )
            }
        }
    }
}

@Composable
private fun MenuRow(
    item: MenuItemDto,
    index: Int,
    sub: Boolean,
    controller: AppController,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val color = if (item.disabled) palette.faint else palette.ink
    val glyph = if (item.checked) "check" else item.icon?.removeSuffix(".svg")
    LaunchedEffect(hovered) {
        if (hovered && !item.disabled) {
            controller.dispatch(CoreCommand.TableMenuHover(index, sub))
        }
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(GfsMetrics.MENU_ROW_HEIGHT.dp)
            .background(
                if (hovered && !item.disabled) palette.hover else Color.Transparent,
                RoundedCornerShape(4.dp),
            )
            .clickable(
                interactionSource = interaction,
                indication = null,
                enabled = !item.disabled,
                onClick = {
                    controller.dispatch(CoreCommand.MenuClick(index, sub))
                },
            )
            .pointerHoverIcon(if (item.disabled) PointerIcon.Default else PointerIcon.Hand)
            .padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(Modifier.width(16.dp), contentAlignment = Alignment.Center) {
            if (glyph != null) {
                GfsIcon(name = glyph, size = 16.dp, color = color)
            }
        }
        BasicText(
            text = item.label,
            style = type.style(13f, color),
            maxLines = 1,
            modifier = Modifier.weight(1f),
        )
        if (item.hint != null) {
            BasicText(
                text = item.hint,
                style = type.style(12f, palette.faint),
                maxLines = 1,
            )
        }
        if (item.hasChildren) {
            GfsIcon(name = "chevron-right", size = 12.dp, color = palette.faint)
        }
    }
}

private fun menuHeight(menu: MenuDto): Dp = menuHeight(menu.items)

private fun menuHeight(items: List<MenuItemDto>): Dp =
    items.sumOf { if (it.separator) 9 else 30 }.dp + 8.dp

private fun itemTop(items: List<MenuItemDto>, index: Int): Dp {
    var top = 4
    for (i in 0 until index.coerceAtMost(items.size)) {
        top += if (items[i].separator) 9 else 30
    }
    return top.dp
}

@Composable
fun TokenMenuOverlay(controller: AppController, meta: MetaSnapshot) {
    if (!meta.tokenMenuOpen || meta.tokens.isEmpty()) return
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val density = LocalDensity.current
    val row = 32
    val height = meta.tokens.size * row + 8 + 2
    val navWidth = if (meta.navExpanded) GfsMetrics.NAV_WIDTH else GfsMetrics.NAV_RAIL

    BoxWithConstraints(Modifier.fillMaxSize()) {
        val windowHeight = maxHeight
        val top = (windowHeight.value - 8f - 36f - 4f - height).dp.coerceAtLeast(4.dp)

        Box(
            Modifier
                .fillMaxSize()
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) { controller.dispatch(CoreCommand.CloseTokenMenu) },
        )

        Column(
            modifier = Modifier
                .offset {
                    IntOffset(with(density) { 4.dp.toPx() }.roundToInt(), with(density) { top.toPx() }.roundToInt())
                }
                .width((navWidth - 8).dp)
                .shadow(12.dp, SaltTheme.shapes.large)
                .background(palette.flyout.copy(alpha = 1f), SaltTheme.shapes.large)
                .border(1.dp, palette.strokeStrong, SaltTheme.shapes.large)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {}
                .padding(4.dp),
        ) {
            meta.tokens.forEachIndexed { index, token ->
                val selected = token.active
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(row.dp)
                        .background(
                            if (selected) Color.Transparent else Color.Transparent,
                            RoundedCornerShape(4.dp),
                        )
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { controller.dispatch(CoreCommand.ActivateToken(token.id)) }
                        .padding(horizontal = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (selected) {
                        Box(
                            Modifier
                                .width(3.dp)
                                .height(16.dp)
                                .background(palette.accent, RoundedCornerShape(2.dp)),
                        )
                        Spacer(Modifier.width(9.dp))
                    }
                    BasicText(
                        text = token.name,
                        style = type.style(13f, if (selected) palette.accent else palette.ink),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (selected) {
                        Spacer(Modifier.weight(1f))
                        GfsIcon("check", 14.dp, palette.accent)
                    }
                }
                if (index == meta.tokens.lastIndex) {
                    Box(Modifier.width(0.dp))
                }
            }
        }
    }
}

@Composable
fun DialogOverlay(controller: AppController, meta: MetaSnapshot) {
    val dialog = meta.dialog ?: return
    val danger = dialog.kind == "delete_token"
    val title = if (danger) "删除 Token" else "同步选中的 Fork"
    val body = if (danger) {
        "确定删除「${dialog.tokenName.orEmpty()}」？此操作无法撤销。"
    } else {
        "确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；" +
            "如果 Fork 有本地改动，可能产生合并提交或冲突。"
    }

    BasicDialog(onDismissRequest = { controller.dispatch(CoreCommand.CloseDialog) }) {
        DialogTitle(title)
        SaltText(
            text = body,
            style = SaltTheme.textStyles.main,
            modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp),
        )
        Row(
            modifier = Modifier.fillMaxWidth().padding(24.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
        ) {
            SaltButton(
                onClick = { controller.dispatch(CoreCommand.CloseDialog) },
                text = "取消",
                appearance = ButtonAppearance.Subtle,
                size = ControlSize.Regular,
            )
            SaltButton(
                onClick = { controller.dispatch(CoreCommand.ConfirmDialog) },
                text = if (danger) "删除" else "开始同步",
                appearance = ButtonAppearance.Filled,
                intent = if (danger) ButtonIntent.Destructive else ButtonIntent.Normal,
                size = ControlSize.Regular,
            )
        }
    }
}
