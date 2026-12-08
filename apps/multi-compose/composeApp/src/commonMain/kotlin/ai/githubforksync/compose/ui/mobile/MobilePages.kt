package ai.githubforksync.compose.ui.mobile

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.RowDto
import ai.githubforksync.compose.core.RowsSnapshot
import ai.githubforksync.compose.core.TokenDto
import ai.githubforksync.compose.platform.PlatformBackHandler
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.theme.status
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsCard
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsEmptyState
import ai.githubforksync.compose.ui.components.GfsIconButton
import ai.githubforksync.compose.ui.components.GfsInfoRow
import ai.githubforksync.compose.ui.components.GfsLoadingState
import ai.githubforksync.compose.ui.components.GfsSegment
import ai.githubforksync.compose.ui.components.GfsSegmented
import ai.githubforksync.compose.ui.components.GfsTextField
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.ExperimentalMaterialApi
import androidx.compose.material.pullrefresh.PullRefreshIndicator
import androidx.compose.material.pullrefresh.pullRefresh
import androidx.compose.material.pullrefresh.rememberPullRefreshState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.unit.sp
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text as SaltText
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlin.math.abs

@OptIn(ExperimentalMaterialApi::class)
@Composable
fun MobileReposPage(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    searchFocus: FocusRequester,
    onSearchFocus: (Boolean) -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    // 详情开合以 Rust 快照为单一真相，与 Flutter/RN/GPUI 一致；
    // 本地状态只负责动画，不再决定可见性。
    val detailsShown = meta.detailsShown && meta.detail != null
    var columnsOpen by remember { mutableStateOf(false) }
    val refresh = rememberPullRefreshState(
        refreshing = meta.loading,
        onRefresh = { controller.dispatch(CoreCommand.LoadRepos) },
    )
    PlatformBackHandler(enabled = detailsShown) {
        controller.dispatch(CoreCommand.ToggleDetails)
    }

    Box(Modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize().imePadding().padding(horizontal = 12.dp)) {
            Spacer(Modifier.height(4.dp))
            SaltText(
                text = "仓库",
                style = SaltTheme.textStyles.largeTitle.copy(fontSize = 24.sp),
                modifier = Modifier.padding(start = 4.dp, bottom = 8.dp),
            )
            GfsTextField(
                value = meta.query,
                onValueChange = { controller.dispatch(CoreCommand.QueryChanged(it)) },
                placeholder = "搜索仓库…",
                prefixIcon = "search",
                focusRequester = searchFocus,
                onFocusChanged = onSearchFocus,
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(8.dp))
            MobileMetrics(meta)
            Spacer(Modifier.height(8.dp))
            FilterChips(controller, meta)
            Spacer(Modifier.height(8.dp))
            Row(
                modifier = Modifier.fillMaxWidth().height(40.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GfsButton(
                    text = "检查",
                    tone = GfsTone.Plain,
                    icon = "refresh-cw",
                    busy = meta.checking,
                    enabled = !meta.checking && !meta.syncing,
                    onClick = { controller.dispatch(CoreCommand.CheckStatus) },
                )
                GfsButton(
                    text = "同步 ${meta.selectedCount}",
                    tone = GfsTone.Accent,
                    icon = "git-fork",
                    busy = meta.syncing,
                    onClick = { controller.dispatch(CoreCommand.RequestSync) },
                )
                Spacer(Modifier.weight(1f))
                BasicText(
                    text = "字段",
                    style = type.style(12f, palette.accent),
                    modifier = Modifier
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { columnsOpen = true }
                        .padding(horizontal = 8.dp, vertical = 8.dp),
                )
                BasicText(
                    text = "全选",
                    style = type.style(12f, palette.accent),
                    modifier = Modifier
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) {
                            controller.dispatch(
                                CoreCommand.SelectAllVisible(!meta.allVisibleSelected),
                            )
                        }
                        .padding(horizontal = 8.dp, vertical = 8.dp),
                )
            }
            Spacer(Modifier.height(4.dp))

            Box(Modifier.weight(1f).fillMaxWidth().pullRefresh(refresh)) {
                when {
                    meta.activeTokenName == null && !meta.fixture -> GfsEmptyState(
                        icon = "key-round",
                        title = "还没有可用的 Token",
                        hint = "添加 Token 后即可加载仓库。",
                        modifier = Modifier.fillMaxSize(),
                        action = {
                            GfsButton(
                                text = "添加 Token",
                                tone = GfsTone.Accent,
                                onClick = { controller.dispatch(CoreCommand.SetPage("tokens")) },
                            )
                        },
                    )
                    meta.loading && rows.rows.isEmpty() -> GfsLoadingState(
                        text = "正在加载仓库…",
                        hint = "首次加载会同时获取最新提交时间。",
                        modifier = Modifier.fillMaxSize(),
                    )
                    rows.rows.isEmpty() -> GfsEmptyState(
                        icon = "inbox",
                        title = "暂无仓库",
                        hint = "下拉刷新或调整筛选条件。",
                        modifier = Modifier.fillMaxSize(),
                    )
                    else -> LazyColumn(Modifier.fillMaxSize()) {
                        itemsIndexed(rows.rows, key = { _, row -> row.id }) { index, row ->
                            MobileRepoRow(
                                controller = controller,
                                meta = meta,
                                row = row,
                                index = index,
                                onOpen = {
                                    if (meta.detailsShown && meta.detailId == row.id) {
                                        controller.dispatch(CoreCommand.ToggleDetails)
                                    } else {
                                        controller.dispatch(CoreCommand.ShowDetail(row.id))
                                    }
                                },
                                onLongPress = {
                                    controller.dispatch(CoreCommand.ShowDetail(row.id))
                                    controller.dispatch(
                                        CoreCommand.OpenRepoRowMenu(index, null, 0.0, 0.0),
                                    )
                                },
                            )
                        }
                    }
                }
                PullRefreshIndicator(
                    refreshing = meta.loading,
                    state = refresh,
                    modifier = Modifier.align(Alignment.TopCenter),
                    backgroundColor = palette.surface,
                    contentColor = palette.accent,
                )
            }
        }

        val detail = meta.detail
        if (detailsShown && detail != null) {
            MobileSheet(onDismiss = { controller.dispatch(CoreCommand.ToggleDetails) }) {
                MobileDetail(
                    controller = controller,
                    meta = meta,
                    onClose = {
                        controller.dispatch(CoreCommand.ToggleDetails)
                    },
                )
            }
        }
        if (columnsOpen) {
            MobileColumnsSheet(controller, meta) { columnsOpen = false }
        }
    }
}

@Composable
private fun MobileMetrics(meta: MetaSnapshot) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            MobileMetricCard("仓库", meta.repoCount.toString(), Modifier.weight(1f))
            MobileMetricCard("Fork", meta.forkCount.toString(), Modifier.weight(1f))
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            MobileMetricCard("落后", meta.counts.behind.toString(), Modifier.weight(1f))
            MobileMetricCard("已选", meta.selectedCount.toString(), Modifier.weight(1f))
        }
    }
}

@Composable
private fun MobileMetricCard(label: String, value: String, modifier: Modifier) {
    GfsCard(modifier = modifier.height(76.dp)) {
        Column(
            Modifier.fillMaxSize().padding(horizontal = 14.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.Center,
        ) {
            SaltText(text = label, style = SaltTheme.textStyles.sub)
            Spacer(Modifier.height(2.dp))
            SaltText(
                text = value,
                style = SaltTheme.textStyles.largeTitle.copy(fontSize = 22.sp),
            )
        }
    }
}

@Composable
private fun FilterChips(controller: AppController, meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        MobileChip(
            label = if (meta.onlyForks) "Fork" else "全部",
            icon = if (meta.onlyForks) "git-fork" else "list",
            selected = true,
            selectedTint = SaltTheme.colors.text.copy(alpha = 0.07f),
            onClick = { controller.dispatch(CoreCommand.SetOnlyForks(!meta.onlyForks)) },
        )
        listOf(
            Triple("all", "全部", meta.counts.all),
            Triple("behind", "落后", meta.counts.behind),
            Triple("ahead", "领先", meta.counts.ahead),
            Triple("latest", "最新", meta.counts.latest),
            Triple("problem", "异常", meta.counts.problem),
        ).forEach { (key, label, count) ->
            MobileChip(
                label = "$label $count",
                selected = meta.filter == key,
                onClick = { controller.dispatch(CoreCommand.SetFilter(key)) },
            )
        }
    }
}

@Composable
private fun MobileChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    icon: String? = null,
    selectedTint: Color? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier
            .height(32.dp)
            .background(
                if (selected) (selectedTint ?: palette.hoverStrong) else palette.layer,
                RoundedCornerShape(16.dp),
            )
            .border(
                1.dp,
                if (selected) palette.strokeStrong else palette.stroke,
                RoundedCornerShape(16.dp),
            )
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        if (icon != null) {
            GfsIcon(icon, 14.dp, if (selected) palette.ink else palette.muted)
        }
        BasicText(
            text = label,
            style = type.style(12.5f, if (selected) palette.ink else palette.muted),
            maxLines = 1,
        )
    }
}

@Composable
private fun MobileRepoRow(
    controller: AppController,
    meta: MetaSnapshot,
    row: RowDto,
    index: Int,
    onOpen: () -> Unit,
    onLongPress: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val syncSelected = row.id in meta.selectedIds
    val detailSelected = meta.detailsShown && meta.detailId == row.id
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp)
            .height(64.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(
                if (detailSelected) {
                    palette.accent.copy(alpha = 0.12f)
                } else {
                    SaltTheme.colors.subBackground
                },
            )
            .pointerInput(row.id) {
                detectTapGestures(
                    onTap = { onOpen() },
                    onLongPress = { onLongPress() },
                )
            }
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(
            Modifier
                .size(20.dp)
                .background(
                    if (syncSelected) palette.accent else Color.Transparent,
                    RoundedCornerShape(5.dp),
                )
                .border(
                    1.dp,
                    if (syncSelected) palette.accent else palette.strokeStrong,
                    RoundedCornerShape(5.dp),
                )
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    enabled = row.fork,
                ) {
                    controller.dispatch(CoreCommand.SetSyncSelected(row.id, !syncSelected))
                },
            contentAlignment = Alignment.Center,
        ) {
            if (syncSelected) {
                GfsIcon("check", 13.dp, palette.onAccent, strokeWidth = 3f)
            }
        }
        GfsIcon(
            name = if (row.fork) "git-fork" else "book",
            size = 18.dp,
            color = palette.accent,
        )
        Column(Modifier.weight(1f)) {
            BasicText(
                text = "${row.owner}/${row.name}",
                style = type.style(12.5f, palette.ink),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Spacer(Modifier.height(2.dp))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                GfsDot(color = palette.status(row.statusKind), size = 6f)
                BasicText(
                    text = row.statusText,
                    style = type.style(11.5f, palette.muted),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                BasicText(
                    text = "· ${row.updated}",
                    style = type.style(11f, palette.faint),
                    maxLines = 1,
                )
            }
        }
        GfsIcon("chevron-right", 14.dp, palette.faint)
    }
}

@Composable
private fun MobileDetail(controller: AppController, meta: MetaSnapshot, onClose: () -> Unit) {
    val detail = meta.detail ?: return
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(max = 540.dp)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 8.dp),
    ) {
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
                modifier = Modifier.weight(1f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            GfsIconButton(icon = "window-close", tooltip = "关闭", onClick = onClose)
        }
        Spacer(Modifier.height(6.dp))
        BasicText(
            text = detail.description.ifEmpty { "暂无描述" },
            style = type.style(12f, palette.muted),
        )
        Spacer(Modifier.height(8.dp))
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(palette.hover, RoundedCornerShape(6.dp))
                .padding(horizontal = 10.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            GfsDot(color = palette.status(detail.statusKind), size = 7f)
            BasicText(detail.statusText, style = type.style(12.5f, palette.ink))
        }
        if (detail.statusDetail != null) {
            Spacer(Modifier.height(8.dp))
            Box(
                Modifier
                    .fillMaxWidth()
                    .background(palette.danger.copy(alpha = 0.08f), RoundedCornerShape(6.dp))
                    .border(1.dp, palette.danger.copy(alpha = 0.35f), RoundedCornerShape(6.dp))
                    .padding(10.dp),
            ) {
                BasicText(
                    detail.statusDetail,
                    style = type.style(11.5f, palette.danger, lineHeight = 1.45f),
                )
            }
        }
        Spacer(Modifier.height(12.dp))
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
                    .pointerHoverIcon(PointerIcon.Hand)
                    .padding(vertical = 6.dp),
            )
        }
        Spacer(Modifier.height(12.dp))
        Row(
            Modifier.fillMaxWidth(),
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
fun MobileTokensPage(controller: AppController, meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var name by remember { mutableStateOf("") }
    var value by remember { mutableStateOf("") }
    var editingId by remember { mutableStateOf<String?>(null) }

    Column(
        Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .imePadding()
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText("令牌", style = type.display(20f, palette.ink))
        BasicText(
            "Token 保存在本机安全存储中",
            style = type.style(12f, palette.muted),
        )
        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                BasicText(
                    if (editingId == null) "添加 Token" else "编辑 Token",
                    style = type.style(13f, palette.ink),
                )
                GfsTextField(
                    value = name,
                    onValueChange = { name = it },
                    placeholder = "名称（例如 work）",
                    modifier = Modifier.fillMaxWidth(),
                )
                GfsTextField(
                    value = value,
                    onValueChange = { value = it },
                    placeholder = "ghp_…",
                    monospace = true,
                    masked = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    GfsButton(
                        text = if (editingId == null) "保存 Token" else "保存修改",
                        tone = GfsTone.Accent,
                        enabled = name.isNotBlank() && value.isNotBlank(),
                        onClick = {
                            if (controller.saveToken(name, value)) {
                                name = ""
                                value = ""
                                editingId = null
                            }
                        },
                    )
                    if (editingId != null) {
                        GfsButton("取消", GfsTone.Plain, onClick = {
                            controller.dispatch(CoreCommand.CancelEditToken)
                            name = ""
                            value = ""
                            editingId = null
                        })
                    }
                }
            }
        }
        BasicText("已保存的 Token（${meta.tokens.size}）", style = type.style(12f, palette.muted))
        if (meta.tokens.isEmpty()) {
            BasicText("还没有保存任何 Token。", style = type.style(12.5f, palette.muted))
        } else {
            meta.tokens.forEach { token ->
                MobileTokenCard(
                    token = token,
                    onActivate = { controller.dispatch(CoreCommand.ActivateToken(token.id)) },
                    onReveal = { controller.dispatch(CoreCommand.ToggleRevealToken(token.id)) },
                    onEdit = {
                        controller.editToken(token.id)?.let {
                            editingId = it.id
                            name = it.name
                            value = it.value
                        }
                    },
                    onDelete = { controller.dispatch(CoreCommand.OpenDeleteToken(token.id)) },
                )
            }
        }
        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp)) {
                BasicText(
                    "%APPDATA%\\github-fork-sync\\tokens.dat",
                    style = type.mono(11f, palette.muted),
                )
            }
        }
    }
}

@Composable
private fun MobileTokenCard(
    token: TokenDto,
    onActivate: () -> Unit,
    onReveal: () -> Unit,
    onEdit: () -> Unit,
    onDelete: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    GfsCard {
        Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GfsDot(if (token.active) palette.success else palette.faint, 8f)
                BasicText(
                    token.name,
                    style = type.style(13f, palette.ink),
                    modifier = Modifier.weight(1f),
                )
                if (token.active) {
                    BasicText("当前", style = type.style(11f, palette.accent))
                }
            }
            BasicText(
                if (token.revealed) token.value.orEmpty() else token.masked,
                style = type.mono(11f, palette.muted),
            )
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                if (!token.active) {
                    GfsButton("设为当前", GfsTone.Plain, onClick = onActivate)
                }
                GfsIconButton("eye", onClick = onReveal)
                GfsIconButton("pencil", onClick = onEdit)
                GfsIconButton("trash", onClick = onDelete)
            }
        }
    }
}

@Composable
fun MobileSettingsPage(controller: AppController, meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Column(
        Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .imePadding()
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText("设置", style = type.display(20f, palette.ink))
        BasicText("外观、字号、并发与关于信息", style = type.style(12f, palette.muted))

        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                BasicText("外观", style = type.style(13f, palette.ink))
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("system", "跟随系统", "monitor"),
                        GfsSegment("light", "亮色", "sun"),
                        GfsSegment("dark", "暗色", "moon"),
                    ),
                    selectedIndex = when (meta.theme) {
                        "light" -> 1
                        "dark" -> 2
                        else -> 0
                    },
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index ->
                        controller.dispatch(
                            CoreCommand.SetTheme(
                                when (index) {
                                    1 -> "light"
                                    2 -> "dark"
                                    else -> "system"
                                },
                            ),
                        )
                    },
                )
            }
        }
        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                BasicText("字号缩放", style = type.style(13f, palette.ink))
                val scales = listOf(1.0, 1.1, 1.25)
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("100", "100%"),
                        GfsSegment("110", "110%"),
                        GfsSegment("125", "125%"),
                    ),
                    selectedIndex = scales.indices.minByOrNull { abs(scales[it] - meta.fontScale) } ?: 0,
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index -> controller.dispatch(CoreCommand.SetFontScale(scales[index])) },
                )
            }
        }
        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                BasicText("并发数", style = type.style(13f, palette.ink))
                val values = listOf(2, 4, 8)
                GfsSegmented(
                    segments = listOf(
                        GfsSegment("2", "2"),
                        GfsSegment("4", "4"),
                        GfsSegment("8", "8"),
                    ),
                    selectedIndex = values.indices.minByOrNull { abs(values[it] - meta.concurrency) } ?: 1,
                    style = ai.githubforksync.compose.ui.components.GfsSegmentStyle.Full,
                    onSelect = { index -> controller.dispatch(CoreCommand.SetConcurrency(values[index])) },
                )
            }
        }
        GfsCard {
            Column(Modifier.fillMaxWidth().padding(12.dp)) {
                BasicText("GitHub Fork 同步 ${controller.appVersion()}", style = type.style(13f, palette.ink))
                BasicText("Rust + Compose Multiplatform · 跨平台应用", style = type.style(12f, palette.muted))
            }
        }
    }
}
