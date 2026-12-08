package ai.githubforksync.compose.ui.mobile

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.ColumnDto
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsIconButton
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/// 移动端字段与排序面板：与 Flutter/RN 的 ColumnsSheet 功能一致，
/// 但按 SaltUI 的触控尺寸呈现（行 44dp、44dp 热区、底部 sheet）。
@Composable
internal fun MobileColumnsSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onDismiss: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val movable = meta.columns.filter { it.key != "name" && !it.hidden }
    MobileSheet(onDismiss = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 560.dp)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            BasicText("字段与排序", style = type.style(15f, palette.ink))
            SectionLabel("排序")
            meta.columns.forEach { column ->
                SortRow(
                    column = column,
                    currentKey = meta.sortKey,
                    descending = meta.sortDescending,
                    onSort = { ascending ->
                        controller.dispatch(CoreCommand.SetSort(column.key, !ascending))
                    },
                )
            }
            SectionLabel("显示字段")
            meta.columns.forEach { column ->
                val locked = column.key == "name"
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(44.dp)
                        .clip(RoundedCornerShape(6.dp))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                            enabled = !locked,
                        ) {
                            controller.dispatch(CoreCommand.ToggleRepoColumn(column.key))
                        }
                        .padding(horizontal = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    BasicText(
                        text = column.label,
                        style = type.style(13f, if (locked) palette.muted else palette.ink),
                        modifier = Modifier.weight(1f),
                    )
                    if (!column.hidden || locked) {
                        GfsIcon("check", 16.dp, palette.accent)
                    }
                }
            }
            SectionLabel("列顺序")
            movable.forEachIndexed { index, column ->
                Row(
                    modifier = Modifier.fillMaxWidth().height(44.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    BasicText(
                        text = column.label,
                        style = type.style(13f, palette.ink),
                        modifier = Modifier.weight(1f),
                    )
                    GfsIconButton(
                        icon = "chevron-up",
                        enabled = index > 0,
                        tooltip = "上移",
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(2 + index, 2 + index - 1))
                        },
                    )
                    GfsIconButton(
                        icon = "chevron-down",
                        enabled = index + 1 < movable.size,
                        tooltip = "下移",
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(2 + index, 2 + index + 1))
                        },
                    )
                }
            }
            SectionLabel("宽度")
            ToggleRow("自动宽度", meta.layout.autoWidth) {
                controller.dispatch(CoreCommand.SetRepoAutoWidth(!meta.layout.autoWidth))
            }
            ToggleRow("全宽", meta.layout.fullWidth) {
                controller.dispatch(CoreCommand.ToggleRepoFullWidth)
            }
            Spacer(Modifier.height(4.dp))
            GfsButton(
                text = "恢复默认列",
                tone = GfsTone.Plain,
                modifier = Modifier.fillMaxWidth(),
            ) {
                controller.dispatch(CoreCommand.ResetRepoColumns)
            }
        }
    }
}

@Composable
private fun SectionLabel(text: String) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    BasicText(
        text = text,
        style = type.style(12f, palette.muted),
        modifier = Modifier.padding(start = 8.dp, top = 8.dp, bottom = 2.dp),
    )
}

@Composable
private fun SortRow(
    column: ColumnDto,
    currentKey: String,
    descending: Boolean,
    onSort: (ascending: Boolean) -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier.fillMaxWidth().height(44.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        BasicText(
            text = column.label,
            style = type.style(13f, palette.ink),
            modifier = Modifier.weight(1f),
        )
        ChoiceChip("升序", currentKey == column.key && !descending) { onSort(true) }
        ChoiceChip("降序", currentKey == column.key && descending) { onSort(false) }
    }
}

@Composable
private fun ChoiceChip(label: String, selected: Boolean, onClick: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    BasicText(
        text = label,
        style = type.style(12f, if (selected) palette.accent else palette.muted),
        modifier = Modifier
            .clip(RoundedCornerShape(4.dp))
            .background(if (selected) palette.accent.copy(alpha = 0.14f) else Color.Transparent)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = 10.dp, vertical = 7.dp),
    )
}

@Composable
private fun ToggleRow(label: String, checked: Boolean, onClick: () -> Unit) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(44.dp)
            .clip(RoundedCornerShape(6.dp))
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            )
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        BasicText(
            text = label,
            style = type.style(13f, palette.ink),
            modifier = Modifier.weight(1f),
        )
        if (checked) {
            GfsIcon("check", 16.dp, palette.accent)
        }
    }
}
