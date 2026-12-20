package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsSpinner
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.ButtonDefaults
import top.yukonga.miuix.kmp.basic.Checkbox
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.glass.GlassSegmentedTabRow
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun GfsCheckbox(
    checked: Boolean,
    onCheckedChange: ((Boolean) -> Unit)?,
    modifier: Modifier = Modifier,
    indeterminate: Boolean = false,
    contentDescription: String = if (checked) "已选中" else "未选中",
) {
    val enabled = onCheckedChange != null
    val state = when {
        indeterminate -> ToggleableState.Indeterminate
        checked -> ToggleableState.On
        else -> ToggleableState.Off
    }
    val haptics = LocalHapticFeedback.current
    Box(
        modifier = modifier
            .size(44.dp)
            .clip(CircleShape)
            .semantics {
                role = Role.Checkbox
                this.contentDescription = contentDescription
                this.selected = checked || indeterminate
            }
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = LocalIndication.current,
                enabled = enabled,
                role = Role.Checkbox,
            ) {
                haptics.performHapticFeedback(
                    when (state) {
                        ToggleableState.Off -> HapticFeedbackType.ToggleOn
                        ToggleableState.On -> HapticFeedbackType.ToggleOff
                        ToggleableState.Indeterminate -> HapticFeedbackType.SegmentTick
                    },
                )
                onCheckedChange?.invoke(!checked)
            },
        contentAlignment = Alignment.Center,
    ) {
        Checkbox(
            state = state,
            onClick = null,
            enabled = enabled,
            modifier = Modifier.clearAndSetSemantics { },
        )
    }
}

@Composable
fun GfsSearchField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "搜索仓库…",
    focusRequester: FocusRequester? = null,
    onClear: (() -> Unit)? = null,
) {
    val field = rememberTextFieldState(value)
    SyncTextFieldState(field, value, onValueChange)
    var focused by remember { mutableStateOf(false) }
    TextField(
        state = field,
        modifier = modifier
            .fillMaxWidth()
            .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
            .onFocusChanged { focused = it.isFocused },
        insideMargin = DpSize(14.dp, 10.dp),
        cornerRadius = 20.dp,
        label = placeholder,
        useLabelAsPlaceholder = true,
        lineLimits = TextFieldLineLimits.SingleLine,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        leadingIcon = {
            GfsIcon(
                "search",
                18.dp,
                if (focused) MiuixTheme.colorScheme.primary else MiuixTheme.colorScheme.onSurfaceVariantSummary,
            )
        },
        trailingIcon = if (value.isNotEmpty()) {
            {
                GfsIconButton(
                    icon = "circle-x",
                    contentDescription = "清空搜索",
                    iconSize = 17.dp,
                    tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                    onClick = { onClear?.invoke() ?: onValueChange("") },
                )
            }
        } else null,
    )
}

@Composable
fun GfsFilterChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    count: Int? = null,
) {
    val colors = MiuixTheme.colorScheme
    val buttonColors = if (selected) {
        ButtonDefaults.buttonColorsPrimary()
    } else {
        ButtonDefaults.buttonColors(
            color = colors.surfaceContainer,
            contentColor = colors.onSurface,
        )
    }
    Button(
        onClick = onClick,
        modifier = modifier.height(36.dp).semantics { this.selected = selected },
        minWidth = 0.dp,
        minHeight = 36.dp,
        cornerRadius = 18.dp,
        colors = buttonColors,
        insideMargin = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
    ) {
        val contentColor = LocalContentColor.current
        Text(
            text = label,
            style = MiuixTheme.textStyles.footnote1,
            fontWeight = if (selected) FontWeight.Medium else FontWeight.Normal,
            color = contentColor,
            maxLines = 1,
        )
        if (count != null) {
            Spacer(Modifier.width(4.dp))
            Text(
                text = count.toString(),
                style = MiuixTheme.textStyles.footnote2,
                color = contentColor.copy(alpha = 0.82f),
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
    val colors = MiuixTheme.colorScheme
    GlassSegmentedTabRow(
        tabs = options,
        selectedIndex = selectedIndex.coerceIn(0, options.lastIndex.coerceAtLeast(0)),
        onSelect = onSelect,
        backdrop = rememberLayerBackdrop(),
        modifier = modifier.height(42.dp),
        height = 42.dp,
        surfaceAlpha = 0f,
        stroke = null,
        shadow = null,
        material = null,
        trackColor = colors.secondaryContainer,
        indicatorColor = colors.surfaceContainer,
        selectedContentColor = colors.onSurface,
        contentColor = colors.onSurfaceVariantSummary,
    )
}

@Composable
fun GfsEmptyState(
    icon: String,
    title: String,
    hint: String,
    modifier: Modifier = Modifier,
    action: @Composable () -> Unit = {},
) {
    val colors = MiuixTheme.colorScheme
    Column(
        modifier = modifier.fillMaxWidth().padding(horizontal = 24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(
            Modifier.size(56.dp).background(colors.primary.copy(alpha = 0.12f), CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            GfsIcon(icon, 26.dp, colors.primary)
        }
        Spacer(Modifier.height(10.dp))
        Text(
            text = title,
            style = MiuixTheme.textStyles.title4,
            color = colors.onSurface,
        )
        Spacer(Modifier.height(4.dp))
        Text(
            text = hint,
            style = MiuixTheme.textStyles.body2,
            color = colors.onSurfaceVariantSummary,
        )
        Spacer(Modifier.height(12.dp))
        action()
    }
}

@Composable
fun GfsLoadingState(text: String, modifier: Modifier = Modifier) {
    val colors = MiuixTheme.colorScheme
    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GfsSpinner(size = 32.dp, color = colors.primary)
        Spacer(Modifier.height(12.dp))
        Text(
            text = text,
            style = MiuixTheme.textStyles.body2,
            color = colors.onSurfaceVariantSummary,
        )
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
    color: Color = MiuixTheme.colorScheme.surfaceContainerHigh,
    textColor: Color = MiuixTheme.colorScheme.onSurfaceVariantSummary,
) {
    Box(
        modifier = modifier
            .height(24.dp)
            .background(color, RoundedCornerShape(12.dp))
            .padding(horizontal = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = text,
            style = MiuixTheme.textStyles.footnote2,
            color = textColor,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
