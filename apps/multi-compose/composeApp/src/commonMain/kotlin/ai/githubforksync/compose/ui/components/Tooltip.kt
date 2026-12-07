@file:OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)

package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupProperties
import kotlinx.coroutines.delay

/**
 * GPUI 工具提示：500ms 延迟显示，移出 300ms 后隐藏；14px、1px 描边、
 * 6px 圆角、flyout 面与中等阴影。
 */
@Composable
fun GfsTooltip(
    text: String,
    content: @Composable () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var hovered by remember { mutableStateOf(false) }
    var visible by remember { mutableStateOf(false) }

    LaunchedEffect(hovered) {
        if (hovered) {
            delay(500)
            visible = true
        } else {
            delay(300)
            visible = false
        }
    }

    Box(
        modifier = Modifier.pointerInput(Unit) {
            awaitPointerEventScope {
                while (true) {
                    when (awaitPointerEvent().type) {
                        PointerEventType.Enter -> hovered = true
                        PointerEventType.Exit -> hovered = false
                    }
                }
            }
        },
    ) {
        content()
        if (visible) {
            Popup(
                alignment = Alignment.BottomCenter,
                offset = IntOffset(0, 16),
                properties = PopupProperties(
                    focusable = false,
                    dismissOnBackPress = false,
                    dismissOnClickOutside = false,
                    clippingEnabled = false,
                ),
            ) {
                Box(
                    modifier = Modifier
                        .shadow(4.dp, RoundedCornerShape(6.dp))
                        .background(palette.flyout, RoundedCornerShape(6.dp))
                        .border(1.dp, palette.stroke, RoundedCornerShape(6.dp))
                        .padding(horizontal = 8.dp, vertical = 2.dp),
                ) {
                    BasicText(text = text, style = type.style(14f, palette.ink))
                }
            }
        }
    }
}

/** 供其他组件复用的纯工具提示表面。 */
@Composable
fun GfsTooltipSurface(text: String) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Box(
        modifier = Modifier
            .shadow(4.dp, RoundedCornerShape(6.dp))
            .background(palette.flyout, RoundedCornerShape(6.dp))
            .border(1.dp, palette.stroke, RoundedCornerShape(6.dp))
            .padding(horizontal = 8.dp, vertical = 2.dp),
    ) {
        BasicText(text = text, style = type.style(14f, palette.ink))
    }
}
