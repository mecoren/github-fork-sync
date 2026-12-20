package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.DetailDto
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.platform.openUrl
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.theme.status
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsPill
import ai.githubforksync.mobile.ui.components.GfsSheet
import ai.githubforksync.mobile.ui.components.GfsSheetHeader
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.jsonPrimitive

@Composable
fun DetailSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onClose: () -> Unit,
) {
    val detail = meta.detail ?: return
    GfsSheet(onDismiss = onClose) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f, fill = false),
        ) {
            DetailHeader(detail, onClose, Modifier.padding(horizontal = 20.dp))
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f, fill = false)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp),
            ) {
                DetailInfo(detail)
            }
            DetailActions(controller, detail, Modifier.padding(horizontal = 16.dp, vertical = 12.dp))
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
    val palette = LocalGfsTheme.current.palette
    GfsCard(modifier = modifier.fillMaxHeight()) {
        Column(Modifier.fillMaxSize()) {
            DetailHeader(detail, onClose, Modifier.padding(horizontal = 16.dp, vertical = 6.dp))
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp),
            ) {
                DetailInfo(detail)
            }
            DetailActions(controller, detail, Modifier.padding(horizontal = 12.dp, vertical = 12.dp))
        }
    }
}

@Composable
private fun DetailHeader(detail: DetailDto, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = modifier.fillMaxWidth().padding(top = 4.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            Modifier
                .size(40.dp)
                .background(if (detail.fork) palette.iconTile else palette.cardHigh, RoundedCornerShape(12.dp)),
            contentAlignment = Alignment.Center,
        ) {
            GfsIcon(
                if (detail.fork) "git-fork" else "book",
                19.dp,
                if (detail.fork) palette.accent else palette.muted,
            )
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            BasicText(
                text = detail.fullName,
                style = type.style(16f, palette.ink, weight = FontWeight.SemiBold),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                GfsPill(if (detail.private) "Private" else "Public")
                BasicText(
                    text = detail.description.ifEmpty { "暂无描述" },
                    style = type.style(12.5f, palette.muted),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        GfsIconButton("window-close", "关闭详情", onClick = onClose, tint = palette.muted, size = 40.dp, iconSize = 18.dp)
    }
}

@Composable
private fun DetailInfo(detail: DetailDto) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        AddressRow("上游仓库", detail.upstreamName ?: "—", detail.upstreamUrl)
        AddressRow("本项目", detail.htmlUrl, detail.htmlUrl)
        Spacer(Modifier.height(2.dp))

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(palette.cardHigh, RoundedCornerShape(12.dp))
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GfsDot(palette.status(detail.statusKind), 7.dp)
            BasicText(
                text = detail.statusText,
                style = type.style(13f, palette.ink, weight = FontWeight.Medium),
                modifier = Modifier.weight(1f),
            )
        }
        if (detail.statusDetail != null) {
            Box(
                Modifier
                    .fillMaxWidth()
                    .background(palette.danger.copy(alpha = 0.08f), RoundedCornerShape(12.dp))
                    .border(1.dp, palette.danger.copy(alpha = 0.32f), RoundedCornerShape(12.dp))
                    .padding(12.dp),
            ) {
                BasicText(
                    text = detail.statusDetail,
                    style = type.style(12.5f, palette.danger, lineHeight = 1.45f),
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
            BasicText(
                text = detail.homepageLabel ?: detail.homepage,
                style = type.style(13f, palette.accent),
                modifier = Modifier
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) { openUrl(detail.homepage) }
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
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(verticalAlignment = Alignment.CenterVertically) {
        BasicText(
            text = label,
            style = type.style(12.5f, palette.muted),
            modifier = Modifier.width(72.dp),
        )
        BasicText(
            text = text,
            style = type.style(13f, if (url == null) palette.muted else palette.accent),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier
                .weight(1f)
                .then(
                    if (url == null) Modifier else Modifier.clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) { openUrl(url) },
                ),
        )
    }
}

@Composable
private fun InfoRow(label: String, value: String) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(verticalAlignment = Alignment.Top) {
        BasicText(
            text = label,
            style = type.style(12.5f, palette.muted),
            modifier = Modifier.width(72.dp),
        )
        BasicText(
            text = value,
            style = type.style(13f, palette.ink),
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
    val palette = LocalGfsTheme.current.palette
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.scrim.copy(alpha = 0.32f))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClose,
            ),
        contentAlignment = Alignment.CenterEnd,
    ) {
        DetailSidePanel(
            controller = controller,
            meta = meta,
            onClose = onClose,
            modifier = Modifier
                .padding(12.dp)
                .width(panelWidth)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                ) {},
        )
    }
}
