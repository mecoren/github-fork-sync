package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.ColumnDto
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.RowsSnapshot
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.theme.status
import ai.githubforksync.compose.ui.components.GfsBadge
import ai.githubforksync.compose.ui.components.GfsCard
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsEmptyState
import ai.githubforksync.compose.ui.components.GfsIconButton
import ai.githubforksync.compose.ui.components.GfsInfoRow
import ai.githubforksync.compose.ui.components.GfsLoadingState
import ai.githubforksync.compose.ui.components.GfsPageHeader
import ai.githubforksync.compose.ui.components.GfsSearchField
import ai.githubforksync.compose.ui.components.GfsSegment
import ai.githubforksync.compose.ui.components.GfsSegmented
import ai.githubforksync.compose.ui.components.GfsSpinner
import ai.githubforksync.compose.ui.components.GfsTone
import ai.githubforksync.compose.ui.components.GfsToolbarDivider
import ai.githubforksync.compose.ui.components.resizeHorizontalCursor
import ai.githubforksync.compose.ui.components.segmentStyle
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text as SaltText
import androidx.compose.foundation.background
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun ReposPage(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    searchFocus: FocusRequester,
    onSearchFocus: (Boolean) -> Unit = {},
) {
    val palette = LocalGfsTheme.current.palette
    Column(
        Modifier.fillMaxSize().padding(
            start = GfsMetrics.PAGE_PADDING.dp,
            end = GfsMetrics.PAGE_PADDING.dp,
            top = GfsMetrics.PAGE_PADDING.dp,
            bottom = 96.dp,
        ),
    ) {
        GfsPageHeader(
            title = "仓库",
            subtitle = "批量同步 Fork 到上游默认分支",
            actions = {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    GfsSearchField(
                        query = meta.query,
                        onQueryChange = { controller.dispatch(CoreCommand.QueryChanged(it)) },
                        focusRequester = searchFocus,
                        width = 240.dp,
                        onFocusChanged = onSearchFocus,
                    )
                    GfsButton(
                        text = "重新加载仓库",
                        tone = GfsTone.Plain,
                        icon = "refresh-cw",
                        busy = meta.loading,
                        enabled = !meta.loading,
                        onClick = { controller.dispatch(CoreCommand.LoadRepos) },
                    )
                }
            },
        )

        Spacer(Modifier.height(12.dp))
        MetricsBand(meta)
        Spacer(Modifier.height(12.dp))

        var draggingDetails by remember { mutableStateOf(false) }
        val detailsWidth by animateDpAsState(
            targetValue = meta.detailsWidth.dp,
            animationSpec = if (draggingDetails) snap() else tween(
                GfsMotion.DETAILS_MS,
                easing = GfsMotion.easeOutCubic,
            ),
            label = "details-width",
        )
        Row(Modifier.weight(1f).fillMaxWidth()) {
            Column(Modifier.weight(1f).fillMaxHeight()) {
                RepoTableCard(controller, meta, rows)
            }
            if (meta.detailsShown) {
                DetailsSplitter(
                    controller = controller,
                    onDragging = { draggingDetails = it },
                )
                DetailsPane(controller, meta, detailsWidth)
            }
        }
    }
}

@Composable
private fun MetricsBand(meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    Row(
        modifier = Modifier.fillMaxWidth().height(112.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        MetricCard(
            label = "仓库总数",
            value = meta.repoCount.toString(),
            hint = "已加载到本地的仓库",
            color = palette.ink,
            modifier = Modifier.weight(1f),
        )
        MetricCard(
            label = "Fork 数",
            value = meta.forkCount.toString(),
            hint = "可检查与同步的 Fork",
            color = palette.accent,
            modifier = Modifier.weight(1f),
        )
        MetricCard(
            label = "落后上游",
            value = meta.counts.behind.toString(),
            hint = "默认分支落后于上游",
            color = palette.warning,
            modifier = Modifier.weight(1f),
        )
        MetricCard(
            label = "已选 Fork",
            value = meta.selectedCount.toString(),
            hint = "将参与批量同步",
            color = palette.accent,
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun MetricCard(
    label: String,
    value: String,
    hint: String,
    color: Color,
    modifier: Modifier = Modifier,
) {
    val type = LocalGfsType.current
    GfsCard(modifier = modifier.fillMaxHeight()) {
        Column(
            modifier = Modifier.fillMaxSize().padding(16.dp),
            verticalArrangement = Arrangement.Center,
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GfsDot(color = color, size = 7f)
                BasicText(text = label, style = type.style(13f, SaltTheme.colors.subText))
            }
            Spacer(Modifier.height(4.dp))
            SaltText(text = value, style = SaltTheme.textStyles.largeTitle)
            Spacer(Modifier.height(2.dp))
            BasicText(
                text = hint,
                style = type.style(12f, SaltTheme.colors.subText),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun MetricCell(
    label: String,
    value: String,
    hint: String,
    color: Color,
    divided: Boolean,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = modifier
            .fillMaxHeight()
            .then(
                if (divided) {
                    Modifier.drawBehind {
                        drawLine(palette.stroke, Offset(0f, 0f), Offset(0f, size.height), 1f)
                    }
                } else {
                    Modifier
                },
            )
            .padding(horizontal = 12.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Row(
            modifier = Modifier.height(16.8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            GfsDot(color = color, size = 6f)
            BasicText(text = label, style = type.style(12f, palette.muted))
        }
        SaltText(
            text = value,
            style = SaltTheme.textStyles.largeTitle,
            maxLines = 1,
        )
        BasicText(
            text = hint,
            style = type.style(12f, palette.muted),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}


@Composable
private fun RepoTableCard(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
) {
    GfsCard(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            Toolbar(controller, meta)
            Box(Modifier.weight(1f).fillMaxWidth()) {
                when {
                    meta.activeTokenName == null && !meta.fixture -> {
                        GfsEmptyState(
                            icon = "key-round",
                            title = "还没有可用的 Token",
                            hint = "添加 Token 后即可加载仓库并检查 Fork 状态。",
                            modifier = Modifier.fillMaxSize(),
                            action = {
                                GfsButton(
                                    text = "添加 Token",
                                    tone = GfsTone.Accent,
                                    onClick = {
                                        controller.dispatch(CoreCommand.SetPage("tokens"))
                                    },
                                )
                            },
                        )
                    }
                    meta.loading -> GfsLoadingState(
                        text = "正在加载仓库…",
                        hint = "首次加载会同时获取每个仓库的最新提交时间。",
                        modifier = Modifier.fillMaxSize(),
                    )
                    rows.rows.isEmpty() -> GfsEmptyState(
                        icon = "inbox",
                        title = "暂无仓库",
                        hint = "调整筛选条件或重新加载仓库。",
                        modifier = Modifier.fillMaxSize(),
                    )
                    else -> RepoTable(controller, meta, rows)
                }
            }
        }
    }
}

@Composable
private fun Toolbar(controller: AppController, meta: MetaSnapshot) {
    val scale = meta.fontScale.toFloat()
    val compact = meta.tableWidth < GfsMetrics.COMPACT_ACTIONS_WIDTH * scale
    val statusStyle = segmentStyle(meta.tableWidth.toFloat(), scale)

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(GfsMetrics.TOOLBAR_HEIGHT.dp)
            .padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GfsSegmented(
            segments = listOf(
                GfsSegment("fork", "Fork", "git-fork"),
                GfsSegment("all", "全部", "list"),
            ),
            selectedIndex = if (meta.onlyForks) 0 else 1,
            style = statusStyle,
            onSelect = { index ->
                controller.dispatch(CoreCommand.SetOnlyForks(index == 0))
            },
        )
        GfsToolbarDivider()
        val filters = listOf(
            Triple("all", "全部", "list"),
            Triple("behind", "落后", "arrow-down"),
            Triple("ahead", "领先", "arrow-up"),
            Triple("latest", "最新", "check"),
            Triple("problem", "异常", "circle-alert"),
        )
        GfsSegmented(
            segments = filters.map { (key, label, icon) ->
                GfsSegment(
                    id = key,
                    label = label,
                    icon = icon,
                    count = when (key) {
                        "all" -> meta.counts.all
                        "behind" -> meta.counts.behind
                        "ahead" -> meta.counts.ahead
                        "latest" -> meta.counts.latest
                        else -> meta.counts.problem
                    },
                )
            },
            selectedIndex = filters.indexOfFirst { it.first == meta.filter }.coerceAtLeast(0),
            style = statusStyle,
            onSelect = { index -> controller.dispatch(CoreCommand.SetFilter(filters[index].first)) },
        )
        Spacer(Modifier.weight(1f))

        if (compact) {
            GfsIconButton(
                icon = "refresh-cw",
                busy = meta.checking,
                enabled = !meta.checking && !meta.syncing,
                tooltip = "检查状态",
                onClick = { controller.dispatch(CoreCommand.CheckStatus) },
            )
            GfsIconButton(
                icon = "git-fork",
                busy = meta.syncing,
                tooltip = "同步选中",
                onClick = { controller.dispatch(CoreCommand.RequestSync) },
            )
        } else {
            GfsButton(
                text = "检查状态",
                tone = GfsTone.Plain,
                icon = "refresh-cw",
                busy = meta.checking,
                enabled = !meta.checking && !meta.syncing,
                onClick = { controller.dispatch(CoreCommand.CheckStatus) },
            )
            GfsButton(
                text = "同步选中 (${meta.selectedCount})",
                tone = GfsTone.Accent,
                icon = "git-fork",
                busy = meta.syncing,
                onClick = { controller.dispatch(CoreCommand.RequestSync) },
            )
        }
        GfsIconButton(
            icon = "panel-right",
            toggled = meta.detailsShown,
            tooltip = "显示或隐藏详情栏",
            onClick = { controller.dispatch(CoreCommand.ToggleDetails) },
        )
    }
}

@Composable
private fun DetailsSplitter(controller: AppController, onDragging: (Boolean) -> Unit) {
    val palette = LocalGfsTheme.current.palette
    var originX by remember { mutableFloatStateOf(0f) }
    Box(
        Modifier
            .width(1.dp)
            .fillMaxHeight()
            .background(palette.stroke)
            .onGloballyPositioned { originX = it.positionInWindow().x },
    ) {
        Box(
            Modifier
                .offset(x = (-4).dp)
                .width(8.dp)
                .fillMaxHeight()
                .pointerHoverIcon(resizeHorizontalCursor())
                .pointerInput(Unit) {
                    detectDragGestures(
                        onDragStart = {
                            onDragging(true)
                            controller.dispatch(CoreCommand.BeginDetailsDrag(originX.toDouble()))
                        },
                        onDrag = { change, _ ->
                            change.consume()
                            controller.dispatch(
                                CoreCommand.DragDetails(
                                    (originX - 4f + change.position.x).toDouble(),
                                ),
                            )
                        },
                        onDragEnd = {
                            controller.dispatch(CoreCommand.EndDetailsDrag)
                            onDragging(false)
                        },
                    )
                }
                .pointerInput(Unit) {
                    detectTapGestures(onDoubleTap = {
                        controller.dispatch(CoreCommand.ResetDetailsWidth)
                    })
                },
        )
    }
}

@Composable
private fun DetailsPane(controller: AppController, meta: MetaSnapshot, width: Dp) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val detail = meta.detail
    Column(
        Modifier
            .width(width)
            .fillMaxHeight()
            .background(palette.layer),
    ) {
        if (detail == null) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    GfsIcon(name = "inbox", size = 40.dp, color = palette.faint)
                    Spacer(Modifier.height(12.dp))
                    BasicText(text = "选择仓库", style = type.style(13.5f, palette.ink))
                }
            }
            return@Column
        }

        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GfsIcon(
                    name = if (detail.fork) "git-fork" else "book",
                    size = 20.dp,
                    color = palette.accent,
                )
                BasicText(
                    text = detail.fullName,
                    style = type.style(14f, palette.ink),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                GfsBadge(text = if (detail.private) "Private" else "Public")
            }
            Spacer(Modifier.height(6.dp))
            BasicText(
                text = detail.description.ifEmpty { "暂无描述" },
                style = type.style(12f, palette.muted),
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (detail.upstreamUrl != null) {
                Spacer(Modifier.height(8.dp))
                InfoLink(label = "上游仓库", text = detail.upstreamUrl, url = detail.upstreamUrl)
            }
            Spacer(Modifier.height(4.dp))
            InfoLink(label = "本项目", text = detail.htmlUrl, url = detail.htmlUrl)
        }

        Box(Modifier.fillMaxWidth().height(1.dp).background(palette.stroke))

        Column(
            Modifier.weight(1f).fillMaxWidth().padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(palette.hover, RoundedCornerShape(6.dp))
                    .padding(horizontal = 10.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                GfsDot(color = palette.status(detail.statusKind), size = 7f)
                BasicText(text = detail.statusText, style = type.style(12.5f, palette.ink))
                if (detail.busyCheck || detail.busySync) {
                    Spacer(Modifier.width(6.dp))
                    GfsSpinner(size = 12.dp, color = palette.accent)
                }
            }
            if (detail.statusDetail != null) {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .background(palette.danger.copy(alpha = 0.08f), RoundedCornerShape(6.dp))
                        .border(1.dp, palette.danger.copy(alpha = 0.35f), RoundedCornerShape(6.dp))
                        .padding(10.dp),
                ) {
                    BasicText(
                        text = detail.statusDetail,
                        style = type.style(11.5f, palette.danger, lineHeight = 1.45f),
                    )
                }
            }
            GfsInfoRow("默认分支", detail.defaultBranch)
            GfsInfoRow("上游仓库", detail.upstreamName ?: "—")
            GfsInfoRow("语言", detail.language ?: "—")
            GfsInfoRow("Stars", detail.stars.toString())
            GfsInfoRow("最新提交", detail.latestCommit ?: "—")
            if (detail.homepage != null) {
                BasicText(
                    text = detail.homepageLabel ?: detail.homepage,
                    style = type.style(12f, palette.accent),
                    modifier = Modifier
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { openUrl(detail.homepage) }
                        .pointerHoverIcon(PointerIcon.Hand),
                )
            }
        }

        Box(Modifier.fillMaxWidth().height(1.dp).background(palette.stroke))
        Row(
            modifier = Modifier.fillMaxWidth().padding(12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GfsButton(
                text = "打开",
                tone = GfsTone.Plain,
                icon = "square-arrow-out-up-right",
                modifier = Modifier.weight(1f),
                onClick = { openUrl(detail.htmlUrl) },
            )
            GfsButton(
                text = "检查",
                tone = GfsTone.Plain,
                icon = "refresh-cw",
                busy = detail.busyCheck,
                modifier = Modifier.weight(1f),
                onClick = { controller.dispatch(CoreCommand.CheckSingle(detail.id)) },
            )
            GfsButton(
                text = "同步",
                tone = GfsTone.Accent,
                icon = "git-fork",
                busy = detail.busySync,
                modifier = Modifier.weight(1f),
                onClick = { controller.dispatch(CoreCommand.SyncSingle(detail.id)) },
            )
        }
    }
}

@Composable
private fun InfoLink(label: String, text: String, url: String?) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        BasicText(
            text = label,
            style = type.style(11.5f, palette.muted),
            modifier = Modifier.width(56.dp),
        )
        BasicText(
            text = text,
            style = type.style(11.5f, palette.accent),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier
                .weight(1f)
                .then(
                    if (url != null) {
                        Modifier
                            .clickable(
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                            ) { openUrl(url) }
                            .pointerHoverIcon(PointerIcon.Hand)
                    } else {
                        Modifier
                    },
                ),
        )
    }
}
