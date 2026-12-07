@file:OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)

package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.ColumnDto
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.RowDto
import ai.githubforksync.compose.core.RowsSnapshot
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.theme.status
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsTooltip
import ai.githubforksync.compose.ui.components.resizeHorizontalCursor
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.isShiftPressed
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.sp
import androidx.compose.ui.unit.dp
import com.moriafly.salt.ui.SaltTheme
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.roundToInt

@Composable
fun RepoTable(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val density = LocalDensity.current
    val listState = rememberLazyListState()
    val textMeasurer = rememberTextMeasurer()
    val columns = meta.columns
    val nameColumn = columns.firstOrNull { it.key == "name" } ?: return
    val rest = columns.filter { it.key != "name" }
    val overrides = remember { mutableStateMapOf<String, Float>() }
    var hScroll by remember { mutableFloatStateOf(0f) }

    fun widthOf(column: ColumnDto): Float = overrides[column.key] ?: column.width.toFloat()

    LaunchedEffect(meta.generation) {
        controller.takeScrollTarget()?.let { index ->
            if (rows.rows.isNotEmpty()) {
                listState.animateScrollToItem(index.coerceIn(0, rows.rows.lastIndex))
            }
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize()) {
        val tableWidth = maxWidth
        val fixedWidth = (GfsMetrics.SELECT_WIDTH + widthOf(nameColumn)).dp
        val availableWidth = tableWidth - fixedWidth
        val restWidth = rest.sumOf { widthOf(it).toDouble() }.toFloat().dp
        val maxScroll = with(density) {
            (restWidth - availableWidth).toPx().coerceAtLeast(0f)
        }

        LaunchedEffect(maxScroll) {
            hScroll = hScroll.coerceIn(0f, maxScroll)
        }

        Column(Modifier.fillMaxSize()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(GfsMetrics.HEADER_HEIGHT.dp)
                    .pointerEvents(PointerEventPass.Initial, maxScroll) { event ->
                        if (event.type == PointerEventType.Scroll) {
                            val delta = event.changes.firstOrNull()?.scrollDelta ?: Offset.Zero
                            val shift = event.keyboardModifiers.isShiftPressed
                            if (shift || delta.x != 0f) {
                                val amount = if (shift) delta.y else delta.x
                                hScroll = (hScroll + amount * 50f).coerceIn(0f, maxScroll)
                                event.changes.forEach { it.consume() }
                            }
                        }
                    },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SelectAllCell(meta, onToggle = {
                    controller.dispatch(CoreCommand.SelectAllVisible(!meta.allVisibleSelected))
                })
                HeaderCell(
                    column = nameColumn,
                    width = widthOf(nameColumn).dp,
                    summary = meta.nameSummary,
                    active = meta.sortKey == "name",
                    descending = meta.sortDescending,
                    restIndex = -1,
                    restCount = rest.size,
                    onSort = { toggleSort(controller, meta, "name") },
                    onMenu = { x, y ->
                        controller.dispatch(CoreCommand.OpenRepoHeaderMenu("name", x.toDouble(), y.toDouble()))
                    },
                    onResize = { width ->
                        overrides[nameColumn.key] = width
                    },
                    onResizeEnd = { width ->
                        controller.dispatch(CoreCommand.SetColumnWidth(nameColumn.key, width.toDouble()))
                        overrides.remove(nameColumn.key)
                    },
                    onFit = {
                        fitColumn(controller, meta, rows, nameColumn, textMeasurer, listState, density)
                    },
                    onReorder = null,
                )
                Box(
                    Modifier.weight(1f).fillMaxHeight().clipToBounds(),
                ) {
                    Row(
                        Modifier
                            .offset { IntOffset(-hScroll.roundToInt(), 0) }
                            .height(GfsMetrics.HEADER_HEIGHT.dp),
                    ) {
                        rest.forEachIndexed { index, column ->
                            HeaderCell(
                                column = column,
                                width = widthOf(column).dp,
                                summary = summaryFor(meta, column.key),
                                active = meta.sortKey == column.key,
                                descending = meta.sortDescending,
                                restIndex = index,
                                restCount = rest.size,
                                onSort = { toggleSort(controller, meta, column.key) },
                                onMenu = { x, y ->
                                    controller.dispatch(
                                        CoreCommand.OpenRepoHeaderMenu(column.key, x.toDouble(), y.toDouble()),
                                    )
                                },
                                onResize = { width -> overrides[column.key] = width },
                                onResizeEnd = { width ->
                                    controller.dispatch(
                                        CoreCommand.SetColumnWidth(column.key, width.toDouble()),
                                    )
                                    overrides.remove(column.key)
                                },
                                onFit = {
                                    fitColumn(
                                        controller,
                                        meta,
                                        rows,
                                        column,
                                        textMeasurer,
                                        listState,
                                        density,
                                    )
                                },
                                onReorder = { delta ->
                                    val target = (index + delta).coerceIn(0, rest.lastIndex)
                                    if (target != index) {
                                        controller.dispatch(
                                            CoreCommand.MoveColumn(2 + index, 2 + target),
                                        )
                                    }
                                },
                            )
                        }
                    }
                }
            }

            Box(Modifier.weight(1f).fillMaxWidth()) {
                LazyColumn(
                    state = listState,
                    modifier = Modifier
                        .fillMaxSize()
                        .pointerEvents(PointerEventPass.Initial, maxScroll) { event ->
                            if (event.type == PointerEventType.Scroll) {
                                val delta = event.changes.firstOrNull()?.scrollDelta ?: Offset.Zero
                                val shift = event.keyboardModifiers.isShiftPressed
                                if (shift || delta.x != 0f) {
                                    val amount = if (shift) delta.y else delta.x
                                    hScroll = (hScroll + amount * 50f).coerceIn(0f, maxScroll)
                                    event.changes.forEach { it.consume() }
                                }
                            }
                        },
                ) {
                    itemsIndexed(rows.rows, key = { _, row -> row.id }) { index, row ->
                        RepoRow(
                            controller = controller,
                            meta = meta,
                            row = row,
                            index = index,
                            columns = rest,
                            nameWidth = widthOf(nameColumn).dp,
                            restWidth = { column -> widthOf(column).dp },
                            hScroll = hScroll,
                        )
                    }
                }

                if (maxScroll > 0f) {
                    ScrollbarThumb(
                        modifier = Modifier.align(Alignment.BottomStart)
                            .fillMaxWidth()
                            .height(10.dp),
                        horizontal = true,
                        fraction = with(density) { availableWidth.toPx() } /
                            with(density) { restWidth.toPx() }.coerceAtLeast(1f),
                        scroll = hScroll,
                        maxScroll = maxScroll,
                        onScroll = { hScroll = it },
                    )
                }
                VerticalScrollbar(
                    listState = listState,
                    modifier = Modifier.align(Alignment.TopEnd),
                )
            }
        }

    }
}

private fun toggleSort(controller: AppController, meta: MetaSnapshot, key: String) {
    val descending = if (meta.sortKey == key) !meta.sortDescending else false
    controller.dispatch(CoreCommand.SetSort(key, descending))
}

private fun summaryFor(meta: MetaSnapshot, key: String): String? = when (key) {
    "name" -> meta.nameSummary
    "status" -> meta.behindSummary
    "updated" -> meta.updatedSummary
    else -> null
}

@Composable
private fun SelectAllCell(meta: MetaSnapshot, onToggle: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val all = meta.allVisibleSelected
    val some = meta.visibleSelected > 0 && !all
    Box(
        Modifier.width(GfsMetrics.SELECT_WIDTH.dp).fillMaxHeight(),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            Modifier
                .size(14.dp)
                .clipToBounds()
                .background(
                    if (all) palette.accent else Color.Transparent,
                    SaltTheme.shapes.small,
                )
                .border(
                    1.dp,
                    if (all) palette.accent else palette.strokeStrong,
                    SaltTheme.shapes.small,
                )
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onToggle,
                ),
            contentAlignment = Alignment.Center,
        ) {
            when {
                all -> GfsIcon("check", 11.dp, palette.onAccent, strokeWidth = 3f)
                some -> Box(Modifier.width(8.dp).height(1.5.dp).background(palette.accent))
            }
        }
    }
}

@Composable
private fun HeaderCell(
    column: ColumnDto,
    width: Dp,
    summary: String?,
    active: Boolean,
    descending: Boolean,
    restIndex: Int,
    restCount: Int,
    onSort: () -> Unit,
    onMenu: (Float, Float) -> Unit,
    onResize: (Float) -> Unit,
    onResizeEnd: (Float) -> Unit,
    onFit: () -> Unit,
    onReorder: ((Int) -> Unit)?,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val density = LocalDensity.current
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    var origin by remember { mutableStateOf(Offset.Zero) }
    var dragX by remember { mutableFloatStateOf(0f) }
    val right = column.key == "status" || column.key == "updated"
    val sortable = column.key != "select"

    val content: @Composable () -> Unit = {
        Column(
            modifier = Modifier.fillMaxSize().padding(horizontal = GfsMetrics.CELL_PADDING.dp),
            verticalArrangement = Arrangement.Bottom,
            horizontalAlignment = if (right) Alignment.End else Alignment.Start,
        ) {
            if (summary != null) {
                BasicText(
                    text = summary,
                    style = type.display(15f, palette.ink).copy(lineHeight = 18.75.sp),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Spacer(Modifier.height(2.dp))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                BasicText(
                    text = column.label,
                    style = type.style(12f, if (active) palette.ink else palette.muted),
                    maxLines = 1,
                )
                if (active) {
                    GfsIcon(
                        name = if (descending) "chevron-down" else "chevron-up",
                        size = 12.dp,
                        color = palette.ink,
                    )
                }
            }
        }
    }

    val baseModifier = Modifier
        .width(width)
        .fillMaxHeight()
        .onGloballyPositioned { origin = it.positionInWindow() }
        .hoverable(interaction)
        .pointerHoverIcon(androidx.compose.ui.input.pointer.PointerIcon.Hand)
        .pointerEvents(PointerEventPass.Initial, origin) { event ->
            if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
                val position = event.changes.first().position
                onMenu(origin.x + position.x, origin.y + position.y)
            }
        }

    Box(
        modifier = baseModifier
            .background(if (hovered) palette.hover else Color.Transparent, RoundedCornerShape(4.dp))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                enabled = sortable,
                onClick = onSort,
            )
            .pointerInput(column.key, restIndex) {
                if (sortable && onReorder != null) {
                    detectDragGestures(
                        onDragStart = { dragX = 0f },
                        onDrag = { change, amount ->
                            change.consume()
                            dragX += amount.x
                        },
                        onDragEnd = {
                            val step = with(density) { (width + 2.dp).toPx() }
                            val delta = (dragX / step).roundToInt()
                            if (abs(dragX) > 8f && delta != 0) {
                                onReorder(delta)
                            }
                            dragX = 0f
                        },
                    )
                }
            },
    ) {
        GfsTooltip(text = column.description, content = content)
        ResizeHandle(
            width = width,
            onResize = onResize,
            onResizeEnd = onResizeEnd,
            onFit = onFit,
        )
    }
}

@Composable
private fun ResizeHandle(
    width: Dp,
    onResize: (Float) -> Unit,
    onResizeEnd: (Float) -> Unit,
    onFit: () -> Unit,
) {
    val density = LocalDensity.current
    var current by remember { mutableFloatStateOf(width.value) }
    var dragTotal by remember { mutableFloatStateOf(0f) }
    Box(
        modifier = Modifier
            .offset(x = width - 4.dp)
            .width(8.dp)
            .fillMaxHeight()
            .pointerHoverIcon(resizeHorizontalCursor())
            .pointerInput(width) {
                detectDragGestures(
                    onDragStart = {
                        current = width.value
                        dragTotal = 0f
                    },
                    onDrag = { change, amount ->
                        change.consume()
                        dragTotal += amount.x / density.density
                        current = (width.value + dragTotal).coerceAtLeast(40f)
                        onResize(current)
                    },
                    onDragEnd = { onResizeEnd(current) },
                )
            }
            .pointerInput(width) {
                detectTapGestures(onDoubleTap = { onFit() })
            },
    )
}

@Composable
private fun RepoRow(
    controller: AppController,
    meta: MetaSnapshot,
    row: RowDto,
    index: Int,
    columns: List<ColumnDto>,
    nameWidth: Dp,
    restWidth: (ColumnDto) -> Dp,
    hScroll: Float,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val detailSelected = meta.detailId == row.id
    val syncSelected = row.id in meta.selectedIds
    var origin by remember { mutableStateOf(Offset.Zero) }
    val background = when {
        detailSelected -> palette.accent.copy(alpha = 0.15f)
        hovered -> palette.hover
        syncSelected -> palette.hover
        else -> Color.Transparent
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(GfsMetrics.ROW_HEIGHT.dp)
            .background(background)
            .hoverable(interaction)
            .pointerHoverIcon(androidx.compose.ui.input.pointer.PointerIcon.Hand)
            .onGloballyPositioned { origin = it.positionInWindow() }
            .pointerEvents(PointerEventPass.Initial, origin) { event ->
                if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
                    val position = event.changes.first().position
                    controller.dispatch(CoreCommand.ShowDetail(row.id))
                    controller.dispatch(
                        CoreCommand.OpenRepoRowMenu(
                            rowIndex = index,
                            column = null,
                            x = (origin.x + position.x).toDouble(),
                            y = (origin.y + position.y).toDouble(),
                        ),
                    )
                }
            }
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = { controller.dispatch(CoreCommand.SelectDetail(row.id)) },
            ),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (detailSelected) {
            Box(
                Modifier.width(3.dp).height(14.dp)
                    .background(palette.accent, RoundedCornerShape(2.dp)),
            )
        } else {
            Spacer(Modifier.width(3.dp))
        }
        Box(
            Modifier.width((GfsMetrics.SELECT_WIDTH - 3).dp).fillMaxHeight(),
            contentAlignment = Alignment.Center,
        ) {
            Box(
                modifier = Modifier
                    .size(14.dp)
                    .background(
                        if (syncSelected) palette.accent else Color.Transparent,
                        SaltTheme.shapes.small,
                    )
                    .border(
                        1.dp,
                        if (syncSelected) palette.accent else palette.strokeStrong,
                        SaltTheme.shapes.small,
                    )
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                    ) {
                        controller.dispatch(CoreCommand.SetSyncSelected(row.id, !syncSelected))
                    },
                contentAlignment = Alignment.Center,
            ) {
                if (syncSelected) {
                    GfsIcon("check", 11.dp, palette.onAccent, strokeWidth = 3f)
                }
            }
        }
        Row(
            modifier = Modifier.width(nameWidth).fillMaxHeight()
                .padding(horizontal = GfsMetrics.CELL_PADDING.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GfsIcon(
                name = if (row.fork) "git-fork" else "book",
                size = 16.dp,
                color = if (row.fork) palette.accent else palette.faint,
            )
            Row(
                modifier = Modifier.weight(1f),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                BasicText(
                    text = row.name,
                    style = type.style(13f, palette.ink),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false),
                )
                BasicText(
                    text = row.owner,
                    style = type.style(12f, palette.muted),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.widthIn(max = 180.dp),
                )
            }
        }
        Box(Modifier.weight(1f).fillMaxHeight().clipToBounds()) {
            Row(
                Modifier
                    .offset { IntOffset(-hScroll.roundToInt(), 0) }
                    .fillMaxHeight(),
            ) {
                columns.forEach { column ->
                    Box(
                        Modifier.width(restWidth(column)).fillMaxHeight()
                            .padding(horizontal = GfsMetrics.CELL_PADDING.dp),
                        contentAlignment = Alignment.CenterStart,
                    ) {
                        when (column.key) {
                            "status" -> Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                GfsDot(color = palette.status(row.statusKind), size = 7f)
                                BasicText(
                                    text = row.statusText,
                                    style = type.style(12f, palette.muted),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            "updated" -> BasicText(
                                text = row.updated,
                                style = type.style(12f, palette.muted),
                                maxLines = 1,
                            )
                            "description" -> if (row.description != null) {
                                BasicText(
                                    text = row.description,
                                    style = type.style(12f, palette.muted),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            "homepage" -> if (row.homepageUrl != null) {
                                BasicText(
                                    text = row.homepageLabel ?: "",
                                    style = type.style(12f, palette.accent),
                                    maxLines = 1,
                                    modifier = Modifier
                                        .clickable(
                                            interactionSource = remember { MutableInteractionSource() },
                                            indication = null,
                                        ) { openUrl(row.homepageUrl) },
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun fitColumn(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    column: ColumnDto,
    textMeasurer: TextMeasurer,
    listState: LazyListState,
    density: Density,
) {
    val visible = listState.layoutInfo.visibleItemsInfo.mapNotNull { rows.rows.getOrNull(it.index) }
    var maxWidth = 40f
    visible.forEach { row ->
        val text = when (column.key) {
            "name" -> "${row.owner}/${row.name}"
            "status" -> row.statusText
            "updated" -> row.updated
            "description" -> row.description ?: ""
            "homepage" -> row.homepageLabel ?: ""
            else -> ""
        }
        if (text.isNotEmpty()) {
            val measured = textMeasurer.measure(
                text = text,
                style = TextStyle(fontSize = 12.sp),
                maxLines = 1,
            )
            maxWidth = max(maxWidth, measured.size.width / density.density + 26f)
        }
    }
    val summary = summaryFor(meta, column.key)
    if (summary != null) {
        val measured = textMeasurer.measure(summary, TextStyle(fontSize = 15.sp), maxLines = 1)
        maxWidth = max(maxWidth, measured.size.width / density.density + 26f)
    }
    controller.dispatch(CoreCommand.SetColumnWidth(column.key, maxWidth.toDouble()))
}

@Composable
private fun VerticalScrollbar(listState: LazyListState, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val info = listState.layoutInfo
    val total = info.totalItemsCount
    if (total == 0) return
    val visible = info.visibleItemsInfo
    if (visible.isEmpty()) return
    val first = visible.first().index
    val last = visible.last().index
    val viewport = info.viewportEndOffset - info.viewportStartOffset
    val content = info.visibleItemsInfo.sumOf { it.size } + (total - visible.size) * 30
    val thumbFraction = (viewport.toFloat() / content.toFloat()).coerceIn(0.08f, 1f)
    val scrollFraction = if (total <= 1) 0f else first.toFloat() / (total - 1).toFloat()
    Box(
        modifier = modifier.width(10.dp).fillMaxHeight(),
        contentAlignment = Alignment.CenterEnd,
    ) {
        BoxWithConstraints(Modifier.fillMaxHeight().width(10.dp)) {
            val height = maxHeight
            Box(
                Modifier
                    .offset(y = (height * scrollFraction * (1f - thumbFraction)))
                    .width(6.dp)
                    .height(maxOf(17.dp, height * thumbFraction))
                    .background(palette.scrollThumb, RoundedCornerShape(3.dp)),
            )
        }
    }
}

@Composable
private fun ScrollbarThumb(
    modifier: Modifier,
    horizontal: Boolean,
    fraction: Float,
    scroll: Float,
    maxScroll: Float,
    onScroll: (Float) -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val density = LocalDensity.current
    BoxWithConstraints(modifier) {
        val track = maxWidth
        val thumb = (track * fraction.coerceIn(0f, 1f)).coerceAtLeast(17.dp)
        val share = if (maxScroll <= 0f) 0f else (scroll / maxScroll).coerceIn(0f, 1f)
        Box(
            Modifier
                .offset(x = (track - thumb) * share)
                .align(Alignment.BottomStart)
                .width(thumb)
                .height(4.dp)
                .background(palette.scrollThumb, RoundedCornerShape(2.dp))
                .pointerInput(maxScroll, track) {
                    detectDragGestures { change, amount ->
                        change.consume()
                        onScroll(
                            (scroll + amount.x / with(density) { track.toPx() } * maxScroll)
                                .coerceIn(0f, maxScroll),
                        )
                    }
                },
        )
    }
}


@Composable
private fun Modifier.pointerEvents(
    pass: PointerEventPass,
    key: Any?,
    handler: (PointerEvent) -> Unit,
): Modifier {
    val current by rememberUpdatedState(handler)
    return pointerInput(key) {
        awaitPointerEventScope {
            while (true) {
                current(awaitPointerEvent(pass))
            }
        }
    }
}
