package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

enum class GfsSegmentStyle {
    Full,
    WithoutCounts,
    Icons;

    fun showsLabel(): Boolean = this != Icons
    fun showsCount(): Boolean = this == Full
}

fun segmentStyle(tableWidth: Float, fontScale: Float): GfsSegmentStyle = when {
    tableWidth >= GfsMetrics.SEGMENT_FULL_WIDTH * fontScale -> GfsSegmentStyle.Full
    tableWidth >= GfsMetrics.SEGMENT_WITHOUT_COUNTS_WIDTH * fontScale -> GfsSegmentStyle.WithoutCounts
    else -> GfsSegmentStyle.Icons
}

data class GfsSegment(
    val id: String,
    val label: String,
    val icon: String? = null,
    val count: Int? = null,
)

/** Argus 分段控件：轨道 + 可滑动描边胶囊。 */
@Composable
fun GfsSegmented(
    segments: List<GfsSegment>,
    selectedIndex: Int,
    style: GfsSegmentStyle,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val density = LocalDensity.current
    val bounds = remember { mutableStateMapOf<Int, Pair<Float, Float>>() }
    var ready by remember { mutableStateOf(false) }
    var trackX by remember { mutableFloatStateOf(0f) }
    val left = remember { Animatable(0f) }
    val width = remember { Animatable(0f) }
    val selectedBounds = bounds[selectedIndex]

    LaunchedEffect(selectedIndex, selectedBounds) {
        val target = selectedBounds ?: return@LaunchedEffect
        if (!ready) {
            left.snapTo(target.first)
            width.snapTo(target.second)
            ready = true
        } else {
            launch {
                left.animateTo(
                    targetValue = target.first,
                    animationSpec = tween(GfsMotion.SEGMENT_MS, easing = GfsMotion.easeMove),
                )
            }
            launch {
                width.animateTo(
                    targetValue = target.second,
                    animationSpec = tween(GfsMotion.SEGMENT_MS, easing = GfsMotion.easeMove),
                )
            }
        }
    }

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(6.dp))
            .height(32.dp)
            .background(palette.layer)
            .border(1.dp, palette.stroke, RoundedCornerShape(6.dp))
            .onGloballyPositioned { trackX = it.positionInRoot().x }
            .padding(2.dp),
    ) {
        if (ready) {
            Box(
                modifier = Modifier
                    .offset { IntOffset(left.value.roundToInt(), 1.dp.roundToPx()) }
                    .width(with(density) { width.value.toDp() })
                    .height(30.dp)
                    .shadow(2.dp, CircleShape, clip = false)
                    .border(1.dp, palette.stroke, CircleShape)
                    .padding(1.dp)
                    .background(palette.controlChecked, CircleShape),
            )
        }
        Row(
            horizontalArrangement = Arrangement.spacedBy(2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            segments.forEachIndexed { index, segment ->
                val chosen = index == selectedIndex
                val option = @Composable {
                    SegmentOption(
                        segment = segment,
                        chosen = chosen,
                        style = style,
                        onClick = { onSelect(index) },
                        onBounds = { x, w ->
                            bounds[index] = (x - trackX) to w
                        },
                    )
                }
                if (style != GfsSegmentStyle.Full) {
                    val tip = if (segment.count != null && !style.showsCount()) {
                        "${segment.label} ${segment.count}"
                    } else {
                        segment.label
                    }
                    GfsTooltip(text = tip, content = option)
                } else {
                    option()
                }
            }
        }
    }
}

@Composable
private fun SegmentOption(
    segment: GfsSegment,
    chosen: Boolean,
    style: GfsSegmentStyle,
    onClick: () -> Unit,
    onBounds: (Float, Float) -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val iconOnly = !style.showsLabel()

    Row(
        modifier = Modifier
            .height(26.dp)
            .onGloballyPositioned { coordinates ->
                onBounds(coordinates.positionInRoot().x, coordinates.size.width.toFloat())
            }
            .clip(CircleShape)
            .background(
                when {
                    chosen -> Color.Transparent
                    hovered -> palette.hover
                    else -> Color.Transparent
                },
            )
            .clickable(
                interactionSource = interaction,
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = if (iconOnly) 8.dp else 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (segment.icon != null) {
            GfsIcon(
                name = segment.icon,
                size = 14.dp,
                color = if (chosen) palette.ink else palette.muted,
            )
        }
        if (style.showsLabel()) {
            BasicText(
                text = segment.label,
                style = type.style(13f, if (chosen) palette.ink else palette.muted),
                maxLines = 1,
            )
        }
        if (segment.count != null && style.showsCount()) {
            BasicText(
                text = segment.count.toString(),
                style = type.style(13f, palette.faint),
            )
        }
    }
}
