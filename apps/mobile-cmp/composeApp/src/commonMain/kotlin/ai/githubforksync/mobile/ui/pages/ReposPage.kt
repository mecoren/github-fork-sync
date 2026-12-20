package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.RowDto
import ai.githubforksync.mobile.core.RowsSnapshot
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.theme.status
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsCheckbox
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsEmptyState
import ai.githubforksync.mobile.ui.components.GfsFilterChip
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsLoadingState
import ai.githubforksync.mobile.ui.components.GfsSearchField
import ai.githubforksync.mobile.ui.components.GfsSegmented
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.material.ExperimentalMaterialApi
import androidx.compose.material.pullrefresh.PullRefreshIndicator
import androidx.compose.material.pullrefresh.pullRefresh
import androidx.compose.material.pullrefresh.rememberPullRefreshState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@OptIn(ExperimentalMaterialApi::class)
@Composable
fun ReposPage(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    searchFocus: FocusRequester,
    onSearchFocus: (Boolean) -> Unit,
    bottomPadding: Dp,
    onOpenColumns: () -> Unit,
) {
    val refreshState = rememberPullRefreshState(
        refreshing = meta.loading,
        onRefresh = { controller.dispatch(CoreCommand.LoadRepos) },
    )
    Column(Modifier.fillMaxSize().imePadding()) {
        GfsSearchField(
            value = meta.query,
            onValueChange = { controller.dispatch(CoreCommand.QueryChanged(it)) },
            focusRequester = searchFocus,
            onFocusChanged = onSearchFocus,
            onClear = { controller.dispatch(CoreCommand.ClearSearch) },
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
        )
        Spacer(Modifier.height(8.dp))
        MetricsBand(meta, Modifier.padding(horizontal = 16.dp))
        Spacer(Modifier.height(10.dp))
        FilterSection(controller, meta, onOpenColumns)
        Spacer(Modifier.height(2.dp))
        ListHeader(controller, meta, onOpenColumns)
        Box(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .pullRefresh(refreshState),
        ) {
            when {
                meta.activeTokenName == null && !meta.fixture -> GfsEmptyState(
                    icon = "key-round",
                    title = "请先添加 Token",
                    hint = "添加并选择一个 GitHub Token 后即可加载仓库。",
                    modifier = Modifier.fillMaxSize().padding(bottom = bottomPadding),
                    action = {
                        GfsButton(
                            text = "前往令牌页",
                            icon = "key-round",
                            tone = GfsButtonTone.Primary,
                            onClick = { controller.dispatch(CoreCommand.SetPage("tokens")) },
                        )
                    },
                )

                meta.loading -> GfsLoadingState(
                    text = "正在加载仓库…",
                    modifier = Modifier.fillMaxSize().padding(bottom = bottomPadding),
                )

                rows.rows.isEmpty() -> GfsEmptyState(
                    icon = "inbox",
                    title = "没有匹配的仓库",
                    hint = "调整搜索关键词或筛选条件，或重新加载仓库。",
                    modifier = Modifier.fillMaxSize().padding(bottom = bottomPadding),
                    action = {
                        GfsButton(
                            text = "重新加载仓库",
                            icon = "refresh-cw",
                            tone = GfsButtonTone.Primary,
                            onClick = { controller.dispatch(CoreCommand.LoadRepos) },
                        )
                    },
                )

                else -> LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(top = 2.dp, bottom = bottomPadding),
                ) {
                    itemsIndexed(
                        items = rows.rows,
                        key = { _, row -> row.id },
                        contentType = { _, _ -> "repo" },
                    ) { index, row ->
                        RepoCard(
                            controller = controller,
                            meta = meta,
                            row = row,
                            index = index,
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                        )
                    }
                }
            }
            PullRefreshIndicator(
                refreshing = meta.loading,
                state = refreshState,
                modifier = Modifier.align(Alignment.TopCenter),
                backgroundColor = LocalGfsTheme.current.palette.card,
                contentColor = LocalGfsTheme.current.palette.accent,
            )
        }
    }
}

@Composable
private fun MetricsBand(meta: MetaSnapshot, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    GfsCard(modifier = modifier.fillMaxWidth()) {
        Column(Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth()) {
                MetricCell(
                    label = "仓库总数",
                    value = meta.repoCount.toString(),
                    hint = "已加载到本地的仓库",
                    dot = palette.ink,
                    modifier = Modifier.weight(1f),
                )
                Box(Modifier.width(1.dp).height(58.dp).background(palette.stroke))
                MetricCell(
                    label = "Fork 数",
                    value = meta.forkCount.toString(),
                    hint = "可检查与同步的 Fork",
                    dot = palette.accent,
                    modifier = Modifier.weight(1f),
                )
            }
            Box(Modifier.fillMaxWidth().height(1.dp).background(palette.stroke))
            Row(Modifier.fillMaxWidth()) {
                MetricCell(
                    label = "落后上游",
                    value = meta.counts.behind.toString(),
                    hint = "默认分支落后于上游",
                    dot = palette.warning,
                    modifier = Modifier.weight(1f),
                )
                Box(Modifier.width(1.dp).height(58.dp).background(palette.stroke))
                MetricCell(
                    label = "已选 Fork",
                    value = meta.selectedCount.toString(),
                    hint = "将参与批量同步",
                    dot = palette.accent,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

@Composable
private fun MetricCell(
    label: String,
    value: String,
    hint: String,
    dot: Color,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        modifier = modifier.height(82.dp).padding(horizontal = 14.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            GfsDot(dot, 6.dp)
            BasicText(label, style = type.style(12f, palette.muted), maxLines = 1)
        }
        Spacer(Modifier.height(2.dp))
        BasicText(value, style = type.display(22f, palette.ink), maxLines = 1)
        BasicText(hint, style = type.style(11f, palette.muted, lineHeight = 1.2f), maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun FilterSection(controller: AppController, meta: MetaSnapshot, onOpenColumns: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val busy = meta.checking || meta.syncing
    Column(Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            GfsSegmented(
                options = listOf("Fork", "全部"),
                selectedIndex = if (meta.onlyForks) 0 else 1,
                onSelect = { index -> controller.dispatch(CoreCommand.SetOnlyForks(index == 0)) },
                modifier = Modifier.weight(1f),
            )
            GfsIconButton(
                icon = "refresh-cw",
                contentDescription = "检查状态",
                enabled = !busy,
                tint = if (busy) palette.faint else palette.ink,
                onClick = { controller.dispatch(CoreCommand.CheckStatus) },
            )
            GfsButton(
                text = "同步 ${meta.selectedCount}",
                icon = "git-fork",
                tone = if (meta.selectedCount > 0) GfsButtonTone.Primary else GfsButtonTone.Secondary,
                enabled = !busy,
                busy = meta.syncing,
                compact = true,
                onClick = { controller.dispatch(CoreCommand.RequestSync) },
            )
            GfsIconButton(
                icon = "columns-3",
                contentDescription = "字段与排序",
                onClick = onOpenColumns,
            )
        }
        Spacer(Modifier.height(8.dp))
        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GfsFilterChip("全部", meta.filter == "all", { controller.dispatch(CoreCommand.SetFilter("all")) }, count = meta.counts.all)
            GfsFilterChip("落后", meta.filter == "behind", { controller.dispatch(CoreCommand.SetFilter("behind")) }, count = meta.counts.behind)
            GfsFilterChip("领先", meta.filter == "ahead", { controller.dispatch(CoreCommand.SetFilter("ahead")) }, count = meta.counts.ahead)
            GfsFilterChip("最新", meta.filter == "latest", { controller.dispatch(CoreCommand.SetFilter("latest")) }, count = meta.counts.latest)
            GfsFilterChip("异常", meta.filter == "problem", { controller.dispatch(CoreCommand.SetFilter("problem")) }, count = meta.counts.problem)
            BasicText(
                text = "${meta.viewLen} 条结果",
                style = type.style(11.5f, palette.faint),
                modifier = Modifier.padding(start = 2.dp, end = 8.dp),
            )
        }
    }
}

@Composable
private fun ListHeader(controller: AppController, meta: MetaSnapshot, onOpenColumns: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val some = !meta.allVisibleSelected && meta.visibleSelected > 0
    val sortLabel = when (meta.sortKey) {
        "name" -> "名称"
        "status" -> "状态"
        "updated" -> "最新提交"
        "description" -> "描述"
        else -> "主页"
    }
    Row(
        modifier = Modifier.fillMaxWidth().height(40.dp).padding(start = 10.dp, end = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GfsCheckbox(
            checked = meta.allVisibleSelected,
            indeterminate = some,
            contentDescription = "全选当前结果",
            onCheckedChange = { controller.dispatch(CoreCommand.SelectAllVisible(it)) },
        )
        BasicText(
            text = "${meta.viewLen} 个仓库",
            style = type.display(15f, palette.ink),
            maxLines = 1,
        )
        Spacer(Modifier.weight(1f))
        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(8.dp))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onOpenColumns,
                )
                .padding(horizontal = 6.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(3.dp),
        ) {
            BasicText(
                text = "按$sortLabel${if (meta.sortDescending) "降序" else "升序"}",
                style = type.style(12f, palette.muted),
                maxLines = 1,
            )
            GfsIcon(if (meta.sortDescending) "arrow-down" else "arrow-up", 13.dp, palette.muted)
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun RepoCard(
    controller: AppController,
    meta: MetaSnapshot,
    row: RowDto,
    index: Int,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val haptics = LocalHapticFeedback.current
    val syncSelected = row.id in meta.selectedIds
    val detailSelected = meta.detailsShown && meta.detailId == row.id
    val visible: (String) -> Boolean = { key -> meta.columns.any { it.key == key && !it.hidden } }
    val showDescription = visible("description") && !row.description.isNullOrEmpty()
    val selectedShape = RoundedCornerShape(16.dp)
    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(selectedShape)
            .combinedClickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = { controller.dispatch(CoreCommand.SelectDetail(row.id)) },
                onLongClick = {
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                    controller.dispatch(CoreCommand.OpenRepoRowMenu(index, null, 0.0, 0.0))
                },
            ),
    ) {
        GfsCard(
            modifier = Modifier.fillMaxWidth(),
            color = if (detailSelected) palette.selectionTint else palette.card,
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 4.dp, top = 12.dp, bottom = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    Modifier
                        .size(40.dp)
                        .background(if (row.fork) palette.iconTile else palette.cardHigh, RoundedCornerShape(12.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    GfsIcon(
                        name = if (row.fork) "git-fork" else "book",
                        size = 19.dp,
                        color = if (row.fork) palette.accent else palette.muted,
                    )
                }
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        BasicText(
                            text = row.name,
                            style = type.style(15.5f, palette.ink, weight = FontWeight.SemiBold),
                            modifier = Modifier.weight(1f, fill = false),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(Modifier.width(6.dp))
                        BasicText(
                            text = row.owner,
                            style = type.style(12.5f, palette.faint),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (showDescription) {
                        BasicText(
                            text = row.description.orEmpty(),
                            style = type.style(13f, palette.muted, lineHeight = 1.35f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        if (visible("status")) {
                            val tone = palette.status(row.statusKind)
                            GfsDot(tone, 6.dp)
                            BasicText(
                                text = row.statusText,
                                style = type.style(12f, tone),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        if (visible("status") && visible("updated")) {
                            MetaDot()
                        }
                        if (visible("updated")) {
                            BasicText(
                                text = "更新 ${row.updated}",
                                style = type.style(12f, palette.muted),
                                maxLines = 1,
                            )
                        }
                        if (visible("homepage") && row.homepageLabel != null) {
                            MetaDot()
                            BasicText(
                                text = row.homepageLabel,
                                style = type.style(12f, palette.accent),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f, fill = false),
                            )
                        }
                    }
                }
                if (row.fork) {
                    GfsCheckbox(
                        checked = syncSelected,
                        contentDescription = if (syncSelected) "取消同步 ${row.name}" else "选择同步 ${row.name}",
                        onCheckedChange = { checked ->
                            controller.dispatch(CoreCommand.SetSyncSelected(row.id, checked))
                        },
                    )
                } else {
                    Spacer(Modifier.width(4.dp))
                }
            }
        }
    }
}

@Composable
private fun MetaDot() {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    BasicText("·", style = type.style(12f, palette.faint))
}
