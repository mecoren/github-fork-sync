@file:OptIn(com.moriafly.salt.ui.UnstableSaltUiApi::class)

package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsSpinner
import ai.githubforksync.mobile.theme.LocalGfsFontScale
import ai.githubforksync.mobile.theme.LocalGfsTheme
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.Button
import com.moriafly.salt.ui.ButtonAppearance
import com.moriafly.salt.ui.ButtonIntent
import com.moriafly.salt.ui.Card
import com.moriafly.salt.ui.ControlSize
import com.moriafly.salt.ui.SaltTheme

enum class GfsButtonTone { Primary, Secondary, Danger, Ghost }

/** SaltUI 按钮统一出口：主操作 Filled，次操作 Subtle，危险操作 Destructive。 */
@Composable
fun GfsButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tone: GfsButtonTone = GfsButtonTone.Secondary,
    icon: String? = null,
    busy: Boolean = false,
    enabled: Boolean = true,
    compact: Boolean = false,
) {
    val colors = SaltTheme.colors
    val scale = LocalGfsFontScale.current
    val appearance = when {
        !enabled -> ButtonAppearance.Subtle
        tone == GfsButtonTone.Primary || tone == GfsButtonTone.Danger -> ButtonAppearance.Filled
        tone == GfsButtonTone.Secondary -> ButtonAppearance.Subtle
        else -> ButtonAppearance.Plain
    }
    val contentColor = when {
        !enabled -> colors.subText.copy(alpha = 0.6f)
        tone == GfsButtonTone.Primary || tone == GfsButtonTone.Danger -> colors.onHighlight
        else -> colors.text
    }
    Button(
        onClick = { if (!busy) onClick() },
        modifier = modifier.heightIn(min = if (compact) 36.dp else 44.dp),
        enabled = enabled,
        appearance = appearance,
        intent = if (tone == GfsButtonTone.Danger) ButtonIntent.Destructive else ButtonIntent.Normal,
        size = if (compact) ControlSize.Small else ControlSize.Regular,
    ) {
        if (busy) {
            GfsSpinner(size = 16.dp, color = contentColor)
        } else if (icon != null) {
            GfsIcon(name = icon, size = 16.dp, color = contentColor)
        }
        if (busy || icon != null) Spacer(Modifier.width(6.dp))
        Text(
            text = text,
            color = contentColor,
            fontSize = ((if (compact) 13f else 14f) * scale).sp,
            fontWeight = FontWeight.Medium,
            maxLines = 1,
        )
    }
}

@Composable
fun GfsIconButton(
    icon: String,
    contentDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = LocalGfsTheme.current.palette.ink,
    enabled: Boolean = true,
    size: Dp = 44.dp,
    iconSize: Dp = 20.dp,
    background: Color = Color.Transparent,
) {
    Box(
        modifier = modifier
            .size(size)
            .clip(CircleShape)
            .background(background)
            .semantics {
                role = Role.Button
                this.contentDescription = contentDescription
            }
            .clickable(
                interactionSource = rememberInteraction(),
                indication = null,
                enabled = enabled,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        GfsIcon(
            name = icon,
            size = iconSize,
            color = if (enabled) tint else tint.copy(alpha = 0.35f),
        )
    }
}

@Composable
fun GfsCard(
    modifier: Modifier = Modifier,
    color: Color = LocalGfsTheme.current.palette.card,
    shape: RoundedCornerShape = RoundedCornerShape(16.dp),
    content: @Composable () -> Unit,
) {
    Card(
        modifier = modifier,
        shape = shape,
        color = color,
        border = null,
    ) {
        content()
    }
}

@Composable
fun GfsCardRow(
    modifier: Modifier = Modifier,
    color: Color = LocalGfsTheme.current.palette.card,
    content: @Composable RowScope.() -> Unit,
) {
    Card(
        modifier = modifier,
        shape = RoundedCornerShape(16.dp),
        color = color,
        border = null,
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            content = content,
        )
    }
}

@Composable
private fun rememberInteraction(): MutableInteractionSource = androidx.compose.runtime.remember {
    MutableInteractionSource()
}
