@file:OptIn(com.moriafly.salt.ui.UnstableSaltUiApi::class)

package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.core.ToastDto
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsMotion
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.theme.prefersReducedMotion
import androidx.compose.animation.core.Animatable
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
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.DialogProperties
import com.moriafly.salt.ui.dialog.BasicDialog
import com.moriafly.salt.ui.dialog.DialogTitle

/** 底部抽屉：圆角 24dp、拖动把手、下滑关闭，避让导航栏与输入法。 */
@Composable
fun GfsSheet(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val reduced = prefersReducedMotion()
    val offset = remember { Animatable(1f) }
    val dismissThreshold = with(LocalDensity.current) { 80.dp.toPx() }
    var drag by remember { mutableFloatStateOf(0f) }
    LaunchedEffect(Unit) {
        if (reduced) offset.snapTo(0f) else offset.animateTo(0f, tween(GfsMotion.SHEET_MS, easing = GfsMotion.easeMove))
    }
    BoxWithConstraints(
        modifier = modifier
            .fillMaxSize()
            .background(palette.scrim)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onDismiss,
            ),
        contentAlignment = Alignment.BottomCenter,
    ) {
        val maxSheetHeight = maxHeight * 0.88f
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = maxSheetHeight)
                .graphicsLayer { translationY = offset.value * size.height + drag }
                .shadow(18.dp, RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp), clip = false)
                .clip(RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp))
                .background(palette.card)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {}
                .windowInsetsPadding(androidx.compose.foundation.layout.WindowInsets.navigationBars)
                .imePadding(),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(28.dp)
                    .pointerInput(Unit) {
                        detectVerticalDragGestures(
                            onVerticalDrag = { change, amount ->
                                change.consume()
                                drag = (drag + amount).coerceAtLeast(0f)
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
                    Modifier
                        .width(38.dp)
                        .height(4.dp)
                        .background(palette.strokeStrong, RoundedCornerShape(2.dp)),
                )
            }
            content()
            Spacer(Modifier.height(10.dp))
        }
    }
}

/** SaltUI 确认对话框：用于删除 Token 与同步确认。 */
@Composable
fun GfsConfirmDialog(
    title: String,
    message: String,
    confirmText: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    danger: Boolean = false,
    icon: String = if (danger) "triangle-alert" else "git-fork",
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    BasicDialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(dismissOnClickOutside = false),
    ) {
        Column(
            modifier = Modifier.widthIn(min = 280.dp, max = 420.dp).padding(horizontal = 4.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    Modifier.size(38.dp).background(
                        if (danger) palette.danger.copy(alpha = 0.14f) else palette.iconTile,
                        RoundedCornerShape(12.dp),
                    ),
                    contentAlignment = Alignment.Center,
                ) {
                    GfsIcon(icon, 20.dp, if (danger) palette.danger else palette.accent)
                }
                DialogTitle(text = title)
            }
            BasicText(message, style = type.style(14f, palette.muted, lineHeight = 1.55f))
            Spacer(Modifier.height(2.dp))
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End),
            ) {
                GfsButton("取消", onClick = onDismiss, tone = GfsButtonTone.Secondary, compact = true)
                GfsButton(
                    text = confirmText,
                    onClick = onConfirm,
                    tone = if (danger) GfsButtonTone.Danger else GfsButtonTone.Primary,
                    compact = true,
                )
            }
        }
    }
}

@Composable
fun GfsToast(
    toast: ToastDto,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val (icon, color) = when (toast.kind) {
        "success" -> "circle-check" to palette.success
        "error" -> "circle-x" to palette.danger
        else -> "info" to palette.accent
    }
    val shape = RoundedCornerShape(16.dp)
    Row(
        modifier = modifier
            .widthIn(max = 440.dp)
            .fillMaxWidth()
            .shadow(12.dp, shape)
            .background(palette.cardHigh, shape)
            .border(1.dp, palette.stroke, shape)
            .padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GfsIcon(icon, 18.dp, color)
        BasicText(
            text = toast.text,
            style = type.style(13f, palette.ink, lineHeight = 1.4f),
            modifier = Modifier.weight(1f),
            maxLines = 3,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** 操作面板中的一行：图标、标题、提示、勾选、子菜单箭头。 */
@Composable
fun GfsSheetActionRow(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    icon: String? = null,
    hint: String? = null,
    checked: Boolean = false,
    hasChildren: Boolean = false,
    enabled: Boolean = true,
    destructive: Boolean = false,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val color = when {
        destructive -> palette.danger
        enabled -> palette.ink
        else -> palette.faint
    }
    val glyph = if (checked) "check" else icon?.removeSuffix(".svg")
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(52.dp)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                enabled = enabled,
                onClick = onClick,
            )
            .padding(horizontal = 20.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(Modifier.width(22.dp), contentAlignment = Alignment.Center) {
            if (glyph != null) {
                GfsIcon(glyph, 19.dp, if (checked) palette.accent else color)
            }
        }
        BasicText(
            text = label,
            style = type.style(15f, color),
            modifier = Modifier.weight(1f),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (hint != null) {
            BasicText(text = hint, style = type.style(12.5f, palette.faint), maxLines = 1)
        }
        if (hasChildren) {
            GfsIcon("chevron-right", 16.dp, palette.faint)
        }
    }
}

@Composable
fun GfsSheetHeader(
    title: String,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = modifier.fillMaxWidth().padding(start = 20.dp, end = 8.dp, bottom = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            BasicText(title, style = type.style(18f, palette.ink, weight = androidx.compose.ui.text.font.FontWeight.SemiBold))
            if (subtitle != null) {
                BasicText(subtitle, style = type.style(12.5f, palette.muted))
            }
        }
        GfsIconButton("window-close", "关闭", onClick = onClose, tint = palette.muted, size = 40.dp, iconSize = 18.dp)
    }
}
