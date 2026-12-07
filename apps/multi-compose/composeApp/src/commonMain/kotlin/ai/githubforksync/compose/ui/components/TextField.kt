package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.LocalGfsFontScale
import ai.githubforksync.compose.theme.LocalGfsType
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text

/**
 * SaltUI 3.1.0 没有公开的 TextField/ItemEdit，这里按 SaltUI 的
 * subBackground 面、medium 圆角、highlight 聚焦描边与 main 字号新增一个。
 */
@Composable
fun GfsTextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    prefixIcon: String? = null,
    focusRequester: FocusRequester? = null,
    shortcutHint: String? = null,
    monospace: Boolean = false,
    masked: Boolean = false,
    enabled: Boolean = true,
    shape: androidx.compose.ui.graphics.Shape = SaltTheme.shapes.medium,
    onFocusChanged: (Boolean) -> Unit = {},
    onDone: (() -> Unit)? = null,
) {
    val colors = SaltTheme.colors
    val type = LocalGfsType.current
    val scale = LocalGfsFontScale.current
    var focused by remember { mutableStateOf(false) }
    val filled = value.isNotEmpty()
    val interaction = remember { MutableInteractionSource() }

    val border = when {
        focused -> colors.highlight
        filled -> colors.stroke
        else -> Color.Transparent
    }

    Box(
        modifier = modifier
            .height(40.dp)
            .background(colors.subBackground, shape)
            .border(1.dp, border, shape),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().height(40.dp).padding(start = 12.dp, end = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (prefixIcon != null) {
                GfsIcon(
                    name = prefixIcon,
                    size = 18.dp,
                    color = if (filled) colors.highlight else colors.subText,
                )
                Spacer(Modifier.width(10.dp))
            }
            Box(Modifier.weight(1f)) {
                if (value.isEmpty() && placeholder.isNotEmpty()) {
                    Text(
                        text = placeholder,
                        color = colors.subText,
                        fontSize = (14f * scale).sp,
                        maxLines = 1,
                    )
                }
                BasicTextField(
                    value = value,
                    onValueChange = onValueChange,
                    enabled = enabled,
                    singleLine = true,
                    textStyle = (if (monospace) type.mono(14f, colors.text) else type.style(14f, colors.text)).copy(
                        fontSize = (14f * scale).sp,
                    ),
                    cursorBrush = SolidColor(colors.highlight),
                    visualTransformation = if (masked) {
                        PasswordVisualTransformation()
                    } else {
                        VisualTransformation.None
                    },
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { onDone?.invoke() }),
                    interactionSource = interaction,
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
                        .onFocusChanged {
                            focused = it.isFocused
                            onFocusChanged(it.isFocused)
                        },
                )
            }
            if (filled && enabled) {
                Spacer(Modifier.width(8.dp))
                GfsIcon(
                    name = "circle-x",
                    size = 16.dp,
                    color = colors.subText,
                    modifier = Modifier
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { onValueChange("") }
                        .pointerHoverIcon(PointerIcon.Hand),
                )
            }
        }

        if (shortcutHint != null && value.isEmpty() && !focused) {
            Box(
                modifier = Modifier
                    .align(Alignment.CenterEnd)
                    .padding(end = 10.dp)
                    .border(1.dp, colors.stroke, SaltTheme.shapes.small)
                    .padding(horizontal = 6.dp, vertical = 1.dp),
            ) {
                Text(
                    text = shortcutHint,
                    color = colors.subText,
                    fontSize = (11f * scale).sp,
                )
            }
        }
    }
}

/** 搜索框：标题栏专用，带搜索图标与 Ctrl+F 提示。 */
@Composable
fun GfsSearchField(
    query: String,
    onQueryChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    focusRequester: FocusRequester,
    width: Dp,
    onFocusChanged: (Boolean) -> Unit = {},
) {
    GfsTextField(
        value = query,
        onValueChange = onQueryChange,
        modifier = modifier.width(width),
        placeholder = "搜索仓库…",
        prefixIcon = "search",
        focusRequester = focusRequester,
        shortcutHint = "Ctrl+F",
        shape = androidx.compose.foundation.shape.CircleShape,
        onFocusChanged = onFocusChanged,
    )
}
