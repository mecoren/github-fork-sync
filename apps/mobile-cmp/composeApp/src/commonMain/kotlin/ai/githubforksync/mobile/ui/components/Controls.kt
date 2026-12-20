package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsMotion
import ai.githubforksync.mobile.theme.GfsSpinner
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.theme.prefersReducedMotion
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun GfsCheckbox(
    checked: Boolean,
    onCheckedChange: ((Boolean) -> Unit)?,
    modifier: Modifier = Modifier,
    indeterminate: Boolean = false,
    contentDescription: String = if (checked) "已选中" else "未选中",
) {
    val palette = LocalGfsTheme.current.palette
    val enabled = onCheckedChange != null
    val active = checked || indeterminate
    Box(
        modifier = modifier
            .size(44.dp)
            .clip(CircleShape)
            .semantics {
                role = Role.Checkbox
                this.contentDescription = contentDescription
                this.selected = active
            }
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                enabled = enabled,
            ) { onCheckedChange?.invoke(!checked) },
        contentAlignment = Alignment.Center,
    ) {
        val shape = RoundedCornerShape(6.dp)
        Box(
            modifier = Modifier
                .size(22.dp)
                .background(
                    if (active) palette.accent else palette.card,
                    shape,
                )
                .border(
                    if (active) 0.dp else 1.5.dp,
                    if (active) Color.Transparent else palette.strokeStrong,
                    shape,
                ),
            contentAlignment = Alignment.Center,
        ) {
            if (indeterminate) {
                Box(Modifier.width(10.dp).height(2.dp).background(palette.onAccent, RoundedCornerShape(1.dp)))
            } else if (checked) {
                GfsIcon("check", 14.dp, palette.onAccent, strokeWidth = 3f)
            }
        }
    }
}

@Composable
fun GfsSearchField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "搜索仓库…",
    focusRequester: FocusRequester? = null,
    onFocusChanged: (Boolean) -> Unit = {},
    onClear: (() -> Unit)? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var focused by remember { mutableStateOf(false) }
    val shape = CircleShape
    Row(
        modifier = modifier
            .fillMaxWidth()
            .height(46.dp)
            .background(palette.card, shape)
            .border(1.5.dp, if (focused) palette.accent else Color.Transparent, shape)
            .padding(start = 14.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GfsIcon("search", 18.dp, if (focused) palette.accent else palette.muted)
        Spacer(Modifier.width(8.dp))
        Box(Modifier.weight(1f)) {
            if (value.isEmpty()) {
                BasicText(
                    text = placeholder,
                    style = type.style(15f, palette.muted),
                    maxLines = 1,
                )
            }
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                singleLine = true,
                textStyle = type.style(15f, palette.ink),
                cursorBrush = SolidColor(palette.accent),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = {}),
                modifier = Modifier
                    .fillMaxWidth()
                    .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
                    .onFocusChanged {
                        focused = it.isFocused
                        onFocusChanged(it.isFocused)
                    },
            )
        }
        if (value.isNotEmpty()) {
            GfsIconButton(
                icon = "circle-x",
                contentDescription = "清空搜索",
                size = 38.dp,
                iconSize = 18.dp,
                tint = palette.muted,
                onClick = { onClear?.invoke() ?: onValueChange("") },
            )
        }
    }
}

@Composable
fun GfsFilterChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    count: Int? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val shape = RoundedCornerShape(18.dp)
    Row(
        modifier = modifier
            .height(36.dp)
            .clip(shape)
            .background(if (selected) palette.accent else palette.card, shape)
            .border(1.dp, if (selected) Color.Transparent else palette.stroke, shape)
            .semantics {
                role = Role.Tab
                this.selected = selected
            }
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        BasicText(
            text = label,
            style = type.style(
                13f,
                if (selected) palette.onAccent else palette.ink,
                weight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            ),
            maxLines = 1,
        )
        if (count != null) {
            BasicText(
                text = count.toString(),
                style = type.style(
                    12f,
                    if (selected) palette.onAccent.copy(alpha = 0.82f) else palette.muted,
                ),
                maxLines = 1,
            )
        }
    }
}

@Composable
fun GfsSegmented(
    options: List<String>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val reduced = prefersReducedMotion()
    val trackShape = RoundedCornerShape(14.dp)
    BoxWithConstraints(
        modifier = modifier
            .height(42.dp)
            .clip(trackShape)
            .background(palette.chipTrack, trackShape)
            .padding(3.dp),
    ) {
        val count = options.size.coerceAtLeast(1)
        val itemWidth = (maxWidth - 6.dp) / count
        val indicatorX by animateDpAsState(
            targetValue = itemWidth * selectedIndex.coerceIn(0, count - 1),
            animationSpec = tween(
                durationMillis = if (reduced) 0 else GfsMotion.SEGMENT_MS,
                easing = GfsMotion.easeMove,
            ),
            label = "segment-x",
        )
        Box(
            modifier = Modifier
                .offset(x = indicatorX)
                .width(itemWidth)
                .height(36.dp)
                .shadow(2.dp, RoundedCornerShape(11.dp), clip = false)
                .background(palette.chipSelected, RoundedCornerShape(11.dp)),
        )
        Row(Modifier.fillMaxWidth().height(36.dp)) {
            options.forEachIndexed { index, label ->
                val chosen = index == selectedIndex
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .height(36.dp)
                        .semantics {
                            role = Role.Tab
                            selected = chosen
                        }
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { onSelect(index) },
                    contentAlignment = Alignment.Center,
                ) {
                    BasicText(
                        text = label,
                        style = type.style(
                            14f,
                            if (chosen) palette.chipSelectedText else palette.muted,
                            weight = if (chosen) FontWeight.SemiBold else FontWeight.Normal,
                        ),
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

@Composable
fun GfsEmptyState(
    icon: String,
    title: String,
    hint: String,
    modifier: Modifier = Modifier,
    action: @Composable () -> Unit = {},
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = modifier.fillMaxWidth().padding(horizontal = 24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            Modifier.size(72.dp).background(palette.iconTile, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            GfsIcon(icon, 32.dp, palette.accent)
        }
        Spacer(Modifier.height(14.dp))
        BasicText(title, style = type.style(16f, palette.ink, weight = FontWeight.SemiBold))
        Spacer(Modifier.height(6.dp))
        BasicText(hint, style = type.style(13f, palette.muted))
        Spacer(Modifier.height(16.dp))
        action()
    }
}

@Composable
fun GfsLoadingState(text: String, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GfsSpinner(size = 34.dp, color = palette.accent)
        Spacer(Modifier.height(12.dp))
        BasicText(text, style = type.style(14f, palette.muted))
    }
}

@Composable
fun GfsDot(color: Color, size: Dp = 7.dp) {
    Box(Modifier.size(size).background(color, CircleShape))
}

@Composable
fun GfsPill(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = LocalGfsTheme.current.palette.cardHigh,
    textColor: Color = LocalGfsTheme.current.palette.muted,
) {
    val type = LocalGfsType.current
    Box(
        modifier = modifier
            .height(24.dp)
            .background(color, RoundedCornerShape(12.dp))
            .padding(horizontal = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        BasicText(text, style = type.style(11.5f, textColor), maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
