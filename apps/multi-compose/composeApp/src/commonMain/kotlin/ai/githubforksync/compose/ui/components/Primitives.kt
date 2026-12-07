@file:OptIn(com.moriafly.salt.ui.UnstableSaltUiApi::class)

package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.Card
import com.moriafly.salt.ui.Text as SaltText
import com.moriafly.salt.ui.SaltTheme

@Composable
fun GfsCard(
    modifier: Modifier = Modifier,
    color: Color? = null,
    content: @Composable () -> Unit,
) {
    Card(
        modifier = modifier.shadow(3.dp, SaltTheme.shapes.medium),
        color = color ?: SaltTheme.colors.subBackground,
        border = null,
    ) {
        content()
    }
}

@Composable
fun GfsDot(color: Color, size: Float) {
    Box(
        Modifier
            .size(size.dp)
            .background(color, RoundedCornerShape((size / 2f).dp)),
    )
}

@Composable
fun GfsDivider(
    modifier: Modifier = Modifier,
    color: Color? = null,
    vertical: Boolean = false,
) {
    val palette = LocalGfsTheme.current.palette
    val line = color ?: palette.stroke
    if (vertical) {
        Box(modifier.width(1.dp).background(line))
    } else {
        Box(modifier.fillMaxWidth().height(1.dp).background(line))
    }
}

@Composable
fun GfsPageHeader(
    title: String,
    subtitle: String,
    modifier: Modifier = Modifier,
    actions: @Composable () -> Unit = {},
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = modifier.fillMaxWidth().height(GfsMetrics.PAGE_HEADER_HEIGHT.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Row(
            modifier = Modifier.weight(1f),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SaltText(
                text = title,
                style = SaltTheme.textStyles.largeTitle.copy(fontSize = 28.sp),
                modifier = Modifier.alignByBaseline(),
            )
            Spacer(Modifier.width(10.dp))
            SaltText(
                text = subtitle,
                style = SaltTheme.textStyles.sub,
                modifier = Modifier.alignByBaseline(),
            )
        }
        actions()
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
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GfsIcon(name = icon, size = 40.dp, color = palette.faint)
        Spacer(Modifier.height(12.dp))
        BasicText(text = title, style = type.style(13.5f, palette.ink))
        Spacer(Modifier.height(6.dp))
        BasicText(text = hint, style = type.style(12f, palette.muted))
        Spacer(Modifier.height(12.dp))
        action()
    }
}

@Composable
fun GfsLoadingState(text: String, hint: String, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GfsSpinner(size = 40.dp, color = palette.accent)
        Spacer(Modifier.height(12.dp))
        BasicText(text = text, style = type.style(13.5f, palette.ink))
        Spacer(Modifier.height(6.dp))
        BasicText(text = hint, style = type.style(12f, palette.muted))
    }
}

@Composable
fun GfsInfoRow(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
    valueColor: Color? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(modifier = modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        BasicText(
            text = label,
            style = type.style(12f, palette.muted),
            modifier = Modifier.width(76.dp),
        )
        BasicText(
            text = value,
            style = type.style(12.5f, valueColor ?: palette.ink),
        )
    }
}

@Composable
fun GfsBadge(text: String, icon: String? = null, color: Color? = null) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier
            .height(18.dp)
            .background(color ?: palette.hoverStrong, RoundedCornerShape(9.dp))
            .padding(horizontal = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) {
            GfsIcon(name = icon, size = 11.dp, color = palette.muted)
            Spacer(Modifier.width(4.dp))
        }
        BasicText(text = text, style = type.style(10.5f, palette.muted))
    }
}

@Composable
fun GfsToolbarDivider() {
    val palette = LocalGfsTheme.current.palette
    Box(Modifier.width(1.dp).height(20.dp).background(palette.stroke))
}

@Composable
fun GfsSpacer(height: Dp) {
    Spacer(Modifier.height(height))
}
