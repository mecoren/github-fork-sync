package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.DetailDto
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.platform.openUrl
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.status
import ai.githubforksync.mobile.ui.components.GfsBottomSheet
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsPill
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun DetailSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onClose: () -> Unit,
) {
    val detail = meta.detail ?: return
    GfsBottomSheet(
        onDismissRequest = onClose,
        title = detail.fullName,
        endAction = {
            GfsIconButton(
                icon = "window-close",
                contentDescription = "关闭详情",
                iconSize = 18.dp,
                tint = MiuixTheme.colorScheme.onSurfaceVariantSummary,
                onClick = onClose,
            )
        },
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 560.dp)
                .verticalScroll(rememberScrollState()),
        ) {
            DetailHeader(detail, showName = false)
            DetailInfo(detail)
            Spacer(Modifier.height(12.dp))
            DetailActions(controller, detail)
            Spacer(Modifier.height(8.dp))
        }
    }
}

@Composable
fun DetailSidePanel(
    controller: AppController,
    meta: MetaSnapshot,
    onClose: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val detail = meta.detail ?: return
    GfsCard(modifier = modifier.fillMaxHeight(), cornerRadius = 20.dp) {
        Column(Modifier.fillMaxSize().padding(16.dp)) {
            DetailHeader(detail, onClose)
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
            ) {
                DetailInfo(detail)
            }
            Spacer(Modifier.height(12.dp))
            DetailActions(controller, detail)
        }
    }
}

@Composable
private fun DetailHeader(detail: DetailDto, onClose: (() -> Unit)? = null, showName: Boolean = true) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    Row(
        modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            Modifier
                .size(40.dp)
                .background(
                    if (detail.fork) palette.iconTile else colors.surfaceContainerHigh,
                    RoundedCornerShape(12.dp),
                ),
            contentAlignment = Alignment.Center,
        ) {
            GfsIcon(
                if (detail.fork) "git-fork" else "book",
                19.dp,
                if (detail.fork) palette.accent else colors.onSurfaceVariantSummary,
            )
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            if (showName) {
                Text(
                    text = detail.fullName,
                    style = MiuixTheme.textStyles.headline1,
                    fontWeight = FontWeight.Medium,
                    color = colors.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                GfsPill(if (detail.private) "Private" else "Public")
                Text(
                    text = detail.description.ifEmpty { "暂无描述" },
                    style = MiuixTheme.textStyles.footnote1,
                    color = colors.onSurfaceVariantSummary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        if (onClose != null) {
            GfsIconButton(
                "window-close",
                "关闭详情",
                onClick = onClose,
                tint = colors.onSurfaceVariantSummary,
                iconSize = 18.dp,
            )
        }
    }
}

@Composable
private fun DetailInfo(detail: DetailDto) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        AddressRow("上游仓库", detail.upstreamName ?: "—", detail.upstreamUrl)
        AddressRow("本项目", detail.htmlUrl, detail.htmlUrl)
        Spacer(Modifier.height(2.dp))

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(colors.surfaceContainerHigh, RoundedCornerShape(12.dp))
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GfsDot(palette.status(detail.statusKind), 7.dp)
            Text(
                text = detail.statusText,
                style = MiuixTheme.textStyles.footnote1,
                fontWeight = FontWeight.Medium,
                color = colors.onSurface,
                modifier = Modifier.weight(1f),
            )
        }
        if (detail.statusDetail != null) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .background(colors.error.copy(alpha = 0.08f), RoundedCornerShape(12.dp))
                    .border(1.dp, colors.error.copy(alpha = 0.32f), RoundedCornerShape(12.dp))
                    .padding(12.dp),
            ) {
                Text(
                    text = detail.statusDetail,
                    style = MiuixTheme.textStyles.footnote1,
                    color = colors.error,
                )
            }
        }
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            InfoRow("默认分支", detail.defaultBranch)
            InfoRow("上游仓库", detail.upstreamName ?: "—")
            InfoRow("语言", detail.language ?: "—")
            InfoRow("Stars", detail.stars.toString())
            InfoRow("最新提交", detail.latestCommit ?: "—")
        }
        if (detail.homepage != null) {
            Text(
                text = detail.homepageLabel ?: detail.homepage,
                style = MiuixTheme.textStyles.footnote1,
                color = colors.primary,
                modifier = Modifier
                    .clip(RoundedCornerShape(6.dp))
                    .clickable { openUrl(detail.homepage) }
                    .padding(vertical = 4.dp),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Spacer(Modifier.height(4.dp))
    }
}

@Composable
private fun AddressRow(label: String, text: String, url: String?) {
    val colors = MiuixTheme.colorScheme
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            text = label,
            style = MiuixTheme.textStyles.footnote1,
            color = colors.onSurfaceVariantSummary,
            modifier = Modifier.width(72.dp),
        )
        Text(
            text = text,
            style = MiuixTheme.textStyles.footnote1,
            color = if (url == null) colors.onSurfaceVariantSummary else colors.primary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier
                .weight(1f)
                .then(
                    if (url == null) {
                        Modifier
                    } else {
                        Modifier.clip(RoundedCornerShape(6.dp)).clickable { openUrl(url) }
                    },
                ),
        )
    }
}

@Composable
private fun InfoRow(label: String, value: String) {
    val colors = MiuixTheme.colorScheme
    Row(verticalAlignment = Alignment.Top) {
        Text(
            text = label,
            style = MiuixTheme.textStyles.footnote1,
            color = colors.onSurfaceVariantSummary,
            modifier = Modifier.width(72.dp),
        )
        Text(
            text = value,
            style = MiuixTheme.textStyles.footnote1,
            color = colors.onSurface,
            modifier = Modifier.weight(1f),
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun DetailActions(controller: AppController, detail: DetailDto, modifier: Modifier = Modifier) {
    val disabled = detail.busyCheck || detail.busySync
    Row(
        modifier = modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        GfsButton(
            text = "打开",
            icon = "square-arrow-out-up-right",
            tone = GfsButtonTone.Secondary,
            compact = true,
            modifier = Modifier.weight(1f),
            onClick = { openUrl(detail.htmlUrl) },
        )
        GfsButton(
            text = "检查",
            icon = "refresh-cw",
            tone = GfsButtonTone.Secondary,
            compact = true,
            busy = detail.busyCheck,
            enabled = !disabled,
            modifier = Modifier.weight(1f),
            onClick = { controller.dispatch(CoreCommand.CheckSingle(detail.id)) },
        )
        GfsButton(
            text = "同步",
            icon = "git-fork",
            tone = GfsButtonTone.Primary,
            compact = true,
            busy = detail.busySync,
            enabled = !disabled,
            modifier = Modifier.weight(1f),
            onClick = { controller.dispatch(CoreCommand.SyncSingle(detail.id)) },
        )
    }
}

@Composable
fun DetailSideOverlay(
    controller: AppController,
    meta: MetaSnapshot,
    onClose: () -> Unit,
    panelWidth: androidx.compose.ui.unit.Dp,
) {
    val colors = MiuixTheme.colorScheme
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(colors.windowDimming)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClose,
            ),
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .padding(12.dp),
            contentAlignment = Alignment.CenterEnd,
        ) {
            DetailSidePanel(
                controller = controller,
                meta = meta,
                onClose = onClose,
                modifier = Modifier
                    .width(panelWidth)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) {},
            )
        }
    }
}
