package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsTooltip
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.moriafly.salt.ui.SaltTheme

private data class NavPage(val key: String, val label: String, val icon: String, val color: Color)

private val NavPages = listOf(
    NavPage("repos", "仓库", "git-fork", Color(0xFF3478F6)),
    NavPage("tokens", "令牌", "key-round", Color(0xFFFF9F0A)),
    NavPage("settings", "设置", "settings", Color(0xFF6E7B8B)),
)

private val SIDEBAR_WIDTH = 240f
private val SIDEBAR_RAIL = 64f
private val SIDEBAR_ITEM = 48f

@Composable
fun Nav(
    meta: MetaSnapshot,
    onToggleNav: () -> Unit,
    onPage: (String) -> Unit,
    onTokenMenu: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val expanded = meta.navExpanded
    val width = if (expanded) SIDEBAR_WIDTH else SIDEBAR_RAIL

    Column(
        modifier = Modifier
            .width(width.dp)
            .fillMaxHeight()
            .background(SaltTheme.colors.background),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(56.dp).padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(RoundedCornerShape(9.dp))
                    .background(SaltTheme.colors.subBackground),
                contentAlignment = Alignment.Center,
            ) {
                GfsIcon("git-fork", 20.dp, SaltTheme.colors.highlight)
            }
            Spacer(Modifier.weight(1f))
            GfsTooltip(text = if (expanded) "收起导航" else "展开导航") {
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            onClick = onToggleNav,
                        )
                        .pointerHoverIcon(PointerIcon.Hand),
                    contentAlignment = Alignment.Center,
                ) {
                    GfsIcon("panel-right", 18.dp, palette.muted)
                }
            }
        }

        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            NavPages.forEach { page ->
                val selected = meta.page == page.key
                Box(Modifier.fillMaxWidth().height(SIDEBAR_ITEM.dp)) {
                    if (selected) {
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .fillMaxHeight()
                                .clip(RoundedCornerShape(8.dp))
                                .background(SaltTheme.colors.text.copy(alpha = 0.07f)),
                        )
                        Box(
                            Modifier
                                .offset(x = (-8).dp)
                                .width(3.dp)
                                .height(20.dp)
                                .background(SaltTheme.colors.highlight, RoundedCornerShape(2.dp)),
                        )
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxSize()
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                                onClick = { onPage(page.key) },
                            )
                            .pointerHoverIcon(PointerIcon.Hand)
                            .padding(horizontal = if (expanded) 16.dp else 0.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = if (expanded) {
                            Arrangement.spacedBy(14.dp)
                        } else {
                            Arrangement.Center
                        },
                    ) {
                        GfsIcon(page.icon, 20.dp, page.color)
                        if (expanded) {
                            BasicText(
                                text = page.label,
                                style = type.style(15f, SaltTheme.colors.text),
                                maxLines = 1,
                            )
                        }
                    }
                }
            }
        }

        Spacer(Modifier.weight(1f))

        val hasTokens = meta.tokens.isNotEmpty()
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(SIDEBAR_ITEM.dp)
                .padding(horizontal = 8.dp)
                .clip(RoundedCornerShape(8.dp))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {
                    if (!hasTokens) onPage("tokens") else onTokenMenu()
                }
                .pointerHoverIcon(PointerIcon.Hand)
                .padding(horizontal = if (expanded) 12.dp else 0.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = if (expanded) {
                Arrangement.spacedBy(10.dp)
            } else {
                Arrangement.Center
            },
        ) {
            GfsDot(
                color = if (meta.activeTokenName != null) SaltTheme.colors.success
                else SaltTheme.colors.subText,
                size = 8f,
            )
            if (expanded) {
                BasicText(
                    text = meta.activeTokenName ?: "未选择 Token",
                    style = type.style(13f, SaltTheme.colors.subText),
                    modifier = Modifier.weight(1f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (hasTokens) {
                    GfsIcon("chevron-down", 12.dp, SaltTheme.colors.subText)
                }
            }
        }
        Spacer(Modifier.height(8.dp))
    }
}
