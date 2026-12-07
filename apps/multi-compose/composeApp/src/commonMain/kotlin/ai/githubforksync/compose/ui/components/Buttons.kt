package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.LocalGfsFontScale
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.Button
import com.moriafly.salt.ui.ButtonAppearance
import com.moriafly.salt.ui.ButtonIntent
import com.moriafly.salt.ui.ControlSize
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text

enum class GfsTone { Plain, Accent, Danger, Ghost }

/**
 * SaltUI 按钮的统一出口：原有的 GfsTone 映射到 Salt 的 appearance/intent。
 * SaltUI 没有单独的“控件底 + 底边”样式，这里用 Subtle 作为默认按钮。
 */
@Composable
fun GfsButton(
    text: String,
    tone: GfsTone,
    modifier: Modifier = Modifier,
    icon: String? = null,
    busy: Boolean = false,
    enabled: Boolean = true,
    onClick: () -> Unit,
) {
    val appearance = when (tone) {
        GfsTone.Plain -> ButtonAppearance.Subtle
        GfsTone.Accent, GfsTone.Danger -> ButtonAppearance.Filled
        GfsTone.Ghost -> ButtonAppearance.Plain
    }
    val contentColor = when (tone) {
        GfsTone.Accent, GfsTone.Danger -> SaltTheme.colors.onHighlight
        GfsTone.Plain, GfsTone.Ghost -> SaltTheme.colors.text
    }
    val scale = LocalGfsFontScale.current

    Button(
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        appearance = appearance,
        intent = if (tone == GfsTone.Danger) ButtonIntent.Destructive else ButtonIntent.Normal,
        size = ControlSize.Small,
    ) {
        if (busy) {
            GfsSpinner(size = 16.dp, color = contentColor)
        } else if (icon != null) {
            GfsIcon(name = icon, size = 16.dp, color = contentColor)
        }
        if (busy || icon != null) {
            Spacer(Modifier.width(6.dp))
        }
        Text(text = text, maxLines = 1, fontSize = (13f * scale).sp)
    }
}

@Composable
fun GfsIconButton(
    icon: String,
    modifier: Modifier = Modifier,
    tone: GfsTone = GfsTone.Plain,
    toggled: Boolean = false,
    busy: Boolean = false,
    enabled: Boolean = true,
    tooltip: String? = null,
    onClick: () -> Unit,
) {
    val appearance = when (tone) {
        GfsTone.Plain -> ButtonAppearance.Subtle
        GfsTone.Accent, GfsTone.Danger -> ButtonAppearance.Filled
        GfsTone.Ghost -> ButtonAppearance.Plain
    }
    val contentColor = if (toggled) {
        SaltTheme.colors.highlight
    } else {
        when (tone) {
            GfsTone.Accent, GfsTone.Danger -> SaltTheme.colors.onHighlight
            GfsTone.Plain, GfsTone.Ghost -> SaltTheme.colors.text
        }
    }

    val content: @Composable () -> Unit = {
        Button(
            onClick = onClick,
            modifier = modifier.size(32.dp),
            enabled = enabled,
            appearance = appearance,
            intent = if (tone == GfsTone.Danger) ButtonIntent.Destructive else ButtonIntent.Normal,
            size = ControlSize.Small,
            leadingIcon = {
                if (busy) {
                    GfsSpinner(size = 16.dp, color = contentColor)
                } else {
                    GfsIcon(name = icon, size = 16.dp, color = contentColor)
                }
            },
        )
    }

    if (tooltip != null) {
        GfsTooltip(text = tooltip, content = content)
    } else {
        content()
    }
}
