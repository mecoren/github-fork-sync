package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.RowDto
import ai.githubforksync.mobile.core.RowsSnapshot
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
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
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.GfsSearchField
import ai.githubforksync.mobile.ui.components.GfsSegmented
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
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
import androidx.compose.runtime.Composable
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
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.PullToRefresh
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.utils.PressFeedbackType

@Composable
fun ReposPage(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    searchFocus: FocusRequester,
    bottomPadding: Dp,
    onOpenColumns: () -> Unit,
    actions: @Composable RowScope.() -> Unit,
) {
    val scrollBehavior = MiuixScrollBehavior()
    val backdrop = rememberPageBackdrop()
    GfsPageScaffold(
        title = "仓库",
        backdrop = backdrop,
        scrollBehavior = scrollBehavior,
        actions = actions,
    ) { padding ->
        val listTop = padding.calculateTopPadding() + 8.dp
        val contentPadding = PaddingValues(
            start = 12.dp,
            end = 12.dp,
            top = listTop,
            bottom = bottomPadding,
        )
        PullToRefresh(
            isRefreshing = meta.loading,
            onRefresh = { controller.dispatch(CoreCommand.LoadRepos) },
            modifier = Modifier.fillMaxSize().imePadding(),
            contentPadding = PaddingValues(top = listTop),
            topAppBarScrollBehavior = scrollBehavior,
        ) {
            Box(Modifier.fillMaxSize()) {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = contentPadding,
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    item(key = "search") {
                        GfsSearchField(
                            value = meta.query,
                            onValueChange = { controller.dispatch(CoreCommand.QueryChanged(it)) },
                            focusRequester = searchFocus,
                            onClear = { controller.dispatch(CoreCommand.ClearSearch) },
                            modifier = Modifier.padding(horizontal = 2.dp),
                        )
                    }
                    item(key = "metrics") {
                        MetricsBand(meta)
                    }
                    item(key = "filters") {
                        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            FilterSection(controller, meta, onOpenColumns, showHeader = rows.rows.isNotEmpty())
                        }
                    }
                    when {
                        meta.activeTokenName == null && !meta.fixture -> item(key = "empty-token") {
                            Box(Modifier.fillMaxWidth().padding(top = 8.dp)) {
                                GfsEmptyState(
                                    icon = "key-round",
                                    title = "请先添加 Token",
                                    hint = "添加并选择一个 GitHub Token 后即可加载仓库。",
                                    modifier = Modifier.fillMaxWidth(),
                                    action = {
                                        GfsButton(
                                            text = "前往令牌页",
                                            icon = "key-round",
                                            tone = GfsButtonTone.Primary,
                                            onClick = { controller.dispatch(CoreCommand.SetPage("tokens")) },
                                        )
                                    },
                                )
                            }
                        }

                        meta.loading -> item(key = "loading") {
                            GfsLoadingState(
                                text = "正在加载仓库…",
                                modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                            )
                        }

                        rows.rows.isEmpty() -> item(key = "empty") {
                            Box(Modifier.fillMaxWidth().padding(top = 8.dp)) {
                                GfsEmptyState(
                                    icon = "inbox",
                                    title = "没有匹配的仓库",
                                    hint = "调整搜索关键词或筛选条件，或重新加载仓库。",
                                    modifier = Modifier.fillMaxWidth(),
                                    action = {
                                        GfsButton(
                                            text = "重新加载仓库",
                                            icon = "refresh-cw",
                                            tone = GfsButtonTone.Primary,
                                            onClick = { controller.dispatch(CoreCommand.LoadRepos) },
                                        )
                                    },
                                )
                            }
                        }

                        else -> itemsIndexed(
                            items = rows.rows,
                            key = { _, row -> row.id },
                            contentType = { _, _ -> "repo" },
                        ) { index, row ->
                            RepoCard(
                                controller = controller,
                                meta = meta,
                                row = row,
                                index = index,
                                modifier = Modifier.padding(vertical = 1.dp),
                            )
                        }
                    }
                }
            }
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
    val colors = MiuixTheme.colorScheme
    Column(
        modifier = modifier.height(82.dp).padding(horizontal = 14.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            GfsDot(dot, 6.dp)
            Text(
                text = label,
                style = MiuixTheme.textStyles.footnote2,
                color = colors.onSurfaceVariantSummary,
                maxLines = 1,
            )
        }
        Spacer(Modifier.height(2.dp))
        Text(
            text = value,
            style = MiuixTheme.textStyles.title2,
            fontWeight = FontWeight.SemiBold,
            color = colors.onSurface,
            maxLines = 1,
        )
        Text(
            text = hint,
            style = MiuixTheme.textStyles.footnote2,
            color = colors.onSurfaceVariantSummary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun FilterSection(
    controller: AppController,
    meta: MetaSnapshot,
    onOpenColumns: () -> Unit,
    showHeader: Boolean,
) {
    val colors = MiuixTheme.colorScheme
    val busy = meta.checking || meta.syncing
    Column(Modifier.fillMaxWidth()) {
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            if (maxWidth < 320.dp) {
                // 320dp 窄屏（内容区约 296dp）：分段控件与操作按钮分两行，避免分段文案被压缩成省略号。
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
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
                            icon = "columns-3",
                            contentDescription = "字段与排序",
                            onClick = onOpenColumns,
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        GfsIconButton(
                            icon = "refresh-cw",
                            contentDescription = "检查状态",
                            enabled = !busy,
                            tint = if (busy) colors.onSurfaceVariantActions else colors.onSurface,
                            onClick = { controller.dispatch(CoreCommand.CheckStatus) },
                        )
                        GfsButton(
                            text = "同步 ${meta.selectedCount}",
                            icon = "git-fork",
                            tone = if (meta.selectedCount > 0) GfsButtonTone.Primary else GfsButtonTone.Secondary,
                            enabled = !busy,
                            busy = meta.syncing,
                            compact = true,
                            modifier = Modifier.weight(1f),
                            onClick = { controller.dispatch(CoreCommand.RequestSync) },
                        )
                    }
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth(),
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
                        tint = if (busy) colors.onSurfaceVariantActions else colors.onSurface,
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
            }
        }
        Spacer(Modifier.height(8.dp))
        Row(
            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GfsFilterChip("全部", meta.filter == "all", { controller.dispatch(CoreCommand.SetFilter("all")) }, count = meta.counts.all)
            GfsFilterChip("落后", meta.filter == "behind", { controller.dispatch(CoreCommand.SetFilter("behind")) }, count = meta.counts.behind)
            GfsFilterChip("领先", meta.filter == "ahead", { controller.dispatch(CoreCommand.SetFilter("ahead")) }, count = meta.counts.ahead)
            GfsFilterChip("最新", meta.filter == "latest", { controller.dispatch(CoreCommand.SetFilter("latest")) }, count = meta.counts.latest)
            GfsFilterChip("异常", meta.filter == "problem", { controller.dispatch(CoreCommand.SetFilter("problem")) }, count = meta.counts.problem)
            Text(
                text = "${meta.viewLen} 条结果",
                style = MiuixTheme.textStyles.footnote2,
                color = colors.onSurfaceVariantActions,
                modifier = Modifier.padding(start = 2.dp, end = 8.dp),
                maxLines = 1,
            )
        }
        if (showHeader) {
            ListHeader(controller, meta, onOpenColumns)
        }
    }
}

@Composable
private fun ListHeader(controller: AppController, meta: MetaSnapshot, onOpenColumns: () -> Unit) {
    val colors = MiuixTheme.colorScheme
    val some = !meta.allVisibleSelected && meta.visibleSelected > 0
    val sortLabel = when (meta.sortKey) {
        "name" -> "名称"
        "status" -> "状态"
        "updated" -> "最新提交"
        "description" -> "描述"
        else -> "主页"
    }
    Row(
        modifier = Modifier.fillMaxWidth().height(44.dp).padding(start = 0.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GfsCheckbox(
            checked = meta.allVisibleSelected,
            indeterminate = some,
            contentDescription = "全选当前结果",
            onCheckedChange = { controller.dispatch(CoreCommand.SelectAllVisible(it)) },
        )
        Text(
            text = "${meta.viewLen} 个仓库",
            style = MiuixTheme.textStyles.headline2,
            color = colors.onSurface,
            maxLines = 1,
        )
        Spacer(Modifier.weight(1f))
        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(8.dp))
                .clickable(onClick = onOpenColumns)
                .padding(horizontal = 6.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(3.dp),
        ) {
            Text(
                text = "按$sortLabel${if (meta.sortDescending) "降序" else "升序"}",
                style = MiuixTheme.textStyles.footnote1,
                color = colors.onSurfaceVariantSummary,
                maxLines = 1,
            )
            GfsIcon(if (meta.sortDescending) "arrow-down" else "arrow-up", 13.dp, colors.onSurfaceVariantSummary)
        }
    }
}

@Composable
private fun RepoCard(
    controller: AppController,
    meta: MetaSnapshot,
    row: RowDto,
    index: Int,
    modifier: Modifier = Modifier,
) {
    val palette = LocalGfsTheme.current.palette
    val colors = MiuixTheme.colorScheme
    val haptics = LocalHapticFeedback.current
    val syncSelected = row.id in meta.selectedIds
    val detailSelected = meta.detailsShown && meta.detailId == row.id
    val visible: (String) -> Boolean = { key -> meta.columns.any { it.key == key && !it.hidden } }
    val showDescription = visible("description") && !row.description.isNullOrEmpty()
    Card(
        modifier = modifier.fillMaxWidth(),
        cornerRadius = 16.dp,
        insideMargin = PaddingValues(0.dp),
        colors = CardDefaults.defaultColors(
            color = if (detailSelected) palette.selectionTint else colors.surfaceContainer,
        ),
        pressFeedbackType = PressFeedbackType.Sink,
        onClick = { controller.dispatch(CoreCommand.SelectDetail(row.id)) },
        onLongPress = {
            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
            // 共享层打开行菜单会顺带 show_detail；移动端长按不应急剧弹出详情抽屉，
            // 因此保持长按前的详情可见状态，菜单里的「查看详情」仍会重新打开。
            val keepDetail = meta.detailsShown
            controller.dispatch(CoreCommand.OpenRepoRowMenu(index, null, 0.0, 0.0))
            if (!keepDetail) controller.dispatch(CoreCommand.ToggleDetails)
        },
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 4.dp, top = 12.dp, bottom = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                Modifier
                    .size(40.dp)
                    .background(
                        if (row.fork) palette.iconTile else palette.cardHigh,
                        RoundedCornerShape(12.dp),
                    ),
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
                    Text(
                        text = row.name,
                        style = MiuixTheme.textStyles.headline2,
                        fontWeight = FontWeight.Medium,
                        color = colors.onSurface,
                        modifier = Modifier.weight(1f, fill = false),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        text = row.owner,
                        style = MiuixTheme.textStyles.footnote2,
                        color = colors.onSurfaceVariantActions,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (showDescription) {
                    Text(
                        text = row.description.orEmpty(),
                        style = MiuixTheme.textStyles.footnote1,
                        color = colors.onSurfaceVariantSummary,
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
                        Text(
                            text = row.statusText,
                            style = MiuixTheme.textStyles.footnote2,
                            color = tone,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (visible("status") && visible("updated")) {
                        MetaDot()
                    }
                    if (visible("updated")) {
                        Text(
                            text = "更新 ${row.updated}",
                            style = MiuixTheme.textStyles.footnote2,
                            color = colors.onSurfaceVariantSummary,
                            maxLines = 1,
                        )
                    }
                    if (visible("homepage") && row.homepageLabel != null) {
                        MetaDot()
                        Text(
                            text = row.homepageLabel,
                            style = MiuixTheme.textStyles.footnote2,
                            color = colors.primary,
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

@Composable
private fun MetaDot() {
    Text(
        text = "·",
        style = MiuixTheme.textStyles.footnote2,
        color = MiuixTheme.colorScheme.onSurfaceVariantActions,
    )
}
