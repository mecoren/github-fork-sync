package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsFontScale
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsSpinner
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.draw.shadow
import androidx.compose.foundation.shape.CircleShape
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text as SaltText

@Composable
fun StatusBar(meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(GfsMetrics.statusBarHeight(LocalGfsFontScale.current))
            .padding(start = 16.dp, end = 16.dp, top = 6.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GfsDot(
            color = if (meta.activeTokenName != null) palette.success else palette.faint,
            size = 6f,
        )
        BasicText(
            text = meta.activeTokenName ?: "未选择 Token",
            style = type.style(12f, palette.faint),
            maxLines = 1,
        )
        BasicText(text = "·", style = type.style(12f, palette.faint))
        BasicText(
            text = "${meta.repoCount} 个仓库 / ${meta.forkCount} 个 Fork",
            style = type.style(12f, palette.faint),
            maxLines = 1,
        )
        Spacer(Modifier.weight(1f))

        val progress = meta.progress
        if (progress != null) {
            val phase = if (progress.phase == "sync") "同步" else "检查"
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GfsSpinner(size = 12.dp, color = palette.accent)
                BasicText(
                    text = "$phase ${progress.done}/${progress.total} ${phase}中",
                    style = type.style(12f, palette.faint),
                    maxLines = 1,
                )
                Box(
                    modifier = Modifier
                        .width(120.dp)
                        .height(3.dp)
                        .background(palette.stroke, RoundedCornerShape(1.5.dp)),
                ) {
                    val share = if (progress.total > 0) {
                        (progress.done.toFloat() / progress.total.toFloat()).coerceIn(0f, 1f)
                    } else {
                        0f
                    }
                    if (share > 0f) {
                        Box(
                            Modifier
                                .fillMaxWidth(share)
                                .height(3.dp)
                                .background(palette.accent, RoundedCornerShape(1.5.dp)),
                        )
                    }
                }
            }
        }

        BasicText(
            text = "已选 ${meta.selectedIds.size} · ${meta.concurrency} 并发",
            style = type.style(12f, palette.faint),
            maxLines = 1,
        )
    }
}


/** Salt Player 风格的底部悬浮胶囊：替代原细条状态栏。 */
@Composable
fun FloatingStatusBar(meta: MetaSnapshot, modifier: Modifier = Modifier) {
    val colors = SaltTheme.colors
    Box(
        modifier = modifier.fillMaxWidth().padding(bottom = 20.dp),
        contentAlignment = Alignment.BottomCenter,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth(0.62f)
                .height(68.dp)
                .shadow(20.dp, CircleShape)
                .background(colors.subBackground, CircleShape)
                .padding(horizontal = 22.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            GfsDot(
                color = if (meta.activeTokenName != null) colors.success else colors.subText,
                size = 8f,
            )
            Column {
                SaltText(
                    text = meta.activeTokenName ?: "未选择 Token",
                    style = SaltTheme.textStyles.main.copy(
                        fontSize = 14.sp,
                        fontWeight = androidx.compose.ui.text.font.FontWeight.SemiBold,
                    ),
                    maxLines = 1,
                )
                SaltText(
                    text = "${meta.repoCount} 仓库 · ${meta.forkCount} Fork · 已选 ${meta.selectedIds.size}",
                    style = SaltTheme.textStyles.sub,
                    maxLines = 1,
                )
            }
            Spacer(Modifier.weight(1f))
            val progress = meta.progress
            if (progress != null) {
                GfsSpinner(size = 14.dp, color = colors.highlight)
                SaltText(
                    text = "${if (progress.phase == "sync") "同步" else "检查"} " +
                        "${progress.done}/${progress.total}",
                    style = SaltTheme.textStyles.sub,
                )
                Box(
                    Modifier.width(100.dp).height(4.dp)
                        .background(colors.stroke, CircleShape),
                ) {
                    val share = if (progress.total > 0) {
                        progress.done.toFloat() / progress.total
                    } else 0f
                    Box(
                        Modifier.fillMaxWidth(share.coerceIn(0f, 1f))
                            .height(4.dp)
                            .background(colors.highlight, CircleShape),
                    )
                }
            }
            SaltText(
                text = "${meta.concurrency} 并发",
                style = SaltTheme.textStyles.sub,
            )
        }
    }
}
