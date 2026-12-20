package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.GfsSpinner
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.gfsIconVector
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.ButtonDefaults
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.basic.IconButton
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.ColumnScope

enum class GfsButtonTone { Primary, Secondary, Danger, Ghost }

/** Miuix 按钮统一出口：主操作填充主色，次操作填充次级面，危险操作使用错误色。 */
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
    val colors = when (tone) {
        GfsButtonTone.Primary -> ButtonDefaults.buttonColorsPrimary()
        GfsButtonTone.Danger -> ButtonDefaults.buttonColors(
            color = MiuixTheme.colorScheme.error,
            contentColor = MiuixTheme.colorScheme.onError,
        )
        GfsButtonTone.Secondary -> ButtonDefaults.buttonColors()
        GfsButtonTone.Ghost -> ButtonDefaults.buttonColors(
            color = Color.Transparent,
            disabledColor = Color.Transparent,
            contentColor = MiuixTheme.colorScheme.primary,
            disabledContentColor = MiuixTheme.colorScheme.disabledOnPrimaryButton,
        )
    }
    Button(
        onClick = { if (!busy) onClick() },
        modifier = modifier.heightIn(min = 44.dp),
        enabled = enabled,
        minHeight = 44.dp,
        minWidth = 0.dp,
        cornerRadius = if (compact) 14.dp else 16.dp,
        insideMargin = PaddingValues(
            horizontal = if (compact) 12.dp else 16.dp,
            vertical = if (compact) 6.dp else 10.dp,
        ),
        colors = colors,
    ) {
        val contentColor = LocalContentColor.current
        if (busy) {
            GfsSpinner(size = 16.dp, color = contentColor)
            Spacer(Modifier.width(6.dp))
        } else if (icon != null) {
            GfsIcon(icon, 16.dp, contentColor)
            Spacer(Modifier.width(6.dp))
        }
        Text(
            text = text,
            style = MiuixTheme.textStyles.body2,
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
    val touchSize = maxOf(size, 44.dp)
    IconButton(
        onClick = onClick,
        modifier = modifier.size(touchSize),
        enabled = enabled,
        backgroundColor = background,
        cornerRadius = touchSize / 2f,
        minWidth = touchSize,
        minHeight = touchSize,
    ) {
        GfsIcon(
            name = icon,
            size = iconSize,
            color = if (enabled) tint else tint.copy(alpha = 0.35f),
            contentDescription = contentDescription,
        )
    }
}

@Composable
fun GfsLeadingIcon(icon: String, enabled: Boolean = true) {
    Icon(
        imageVector = remember(icon) { gfsIconVector(icon) },
        contentDescription = null,
        modifier = Modifier.padding(end = 8.dp).size(28.dp),
        tint = if (enabled) MiuixTheme.colorScheme.onBackground else MiuixTheme.colorScheme.disabledOnSecondaryVariant,
    )
}

@Composable
fun GfsCard(
    modifier: Modifier = Modifier,
    color: Color = MiuixTheme.colorScheme.surfaceContainer,
    cornerRadius: Dp = 16.dp,
    content: @Composable ColumnScope.() -> Unit,
) {
    Card(
        modifier = modifier,
        cornerRadius = cornerRadius,
        insideMargin = PaddingValues(0.dp),
        colors = CardDefaults.defaultColors(color = color),
        content = content,
    )
}
