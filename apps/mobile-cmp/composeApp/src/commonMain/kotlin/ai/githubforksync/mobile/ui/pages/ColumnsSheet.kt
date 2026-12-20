package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsCheckbox
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsInlineHint
import ai.githubforksync.mobile.ui.components.GfsSheet
import ai.githubforksync.mobile.ui.components.GfsSheetHeader
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Switch

private val ColumnLabels = mapOf(
    "name" to "名称",
    "status" to "状态",
    "updated" to "最新提交",
    "description" to "描述",
    "homepage" to "主页",
)

/** 字段与排序面板：排序、显隐、顺序、自动宽度/全宽与恢复默认，全部映射到 Rust 布局命令。 */
@Composable
fun ColumnsSheet(
    controller: AppController,
    meta: MetaSnapshot,
    onClose: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    val order = meta.layout.order.ifEmpty {
        listOf("name", "status", "updated", "description", "homepage")
    }
    GfsSheet(onDismiss = onClose) {
        GfsSheetHeader(
            title = "字段与排序",
            subtitle = "点击箭头排序，勾选控制字段显示",
            onClose = onClose,
        )
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 560.dp)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp),
        ) {
            Spacer(Modifier.height(4.dp))
            order.forEach { key ->
                val column = meta.columns.firstOrNull { it.key == key }
                val visible = key == "name" || (column != null && !column.hidden)
                val columnIndex = meta.columns.indexOfFirst { it.key == key }
                val sortActive = meta.sortKey == key
                val ascActive = sortActive && !meta.sortDescending
                val descActive = sortActive && meta.sortDescending
                val canMoveUp = columnIndex > 2
                val canMoveDown = columnIndex >= 2 && columnIndex < meta.columns.lastIndex
                Row(
                    modifier = Modifier.fillMaxWidth().height(52.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    GfsCheckbox(
                        checked = visible,
                        contentDescription = "显示 $key",
                        onCheckedChange = if (key == "name") null else {
                            { controller.dispatch(CoreCommand.ToggleRepoColumn(key)) }
                        },
                    )
                    BasicText(
                        text = ColumnLabels[key] ?: column?.label ?: key,
                        style = type.style(
                            14f,
                            if (visible) palette.ink else palette.faint,
                            weight = if (visible) FontWeight.Medium else FontWeight.Normal,
                        ),
                        modifier = Modifier.weight(1f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    GfsIconButton(
                        icon = "arrow-up",
                        contentDescription = "按${ColumnLabels[key] ?: key}升序",
                        size = 36.dp,
                        iconSize = 16.dp,
                        tint = if (ascActive) palette.accent else palette.muted,
                        background = if (ascActive) palette.iconTile else androidx.compose.ui.graphics.Color.Transparent,
                        onClick = { controller.dispatch(CoreCommand.SetSort(key, false)) },
                    )
                    GfsIconButton(
                        icon = "arrow-down",
                        contentDescription = "按${ColumnLabels[key] ?: key}降序",
                        size = 36.dp,
                        iconSize = 16.dp,
                        tint = if (descActive) palette.accent else palette.muted,
                        background = if (descActive) palette.iconTile else androidx.compose.ui.graphics.Color.Transparent,
                        onClick = { controller.dispatch(CoreCommand.SetSort(key, true)) },
                    )
                    GfsIconButton(
                        icon = "chevron-up",
                        contentDescription = "上移 ${ColumnLabels[key] ?: key}",
                        size = 36.dp,
                        iconSize = 16.dp,
                        enabled = canMoveUp,
                        tint = palette.muted,
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(columnIndex, columnIndex - 1))
                        },
                    )
                    GfsIconButton(
                        icon = "chevron-down",
                        contentDescription = "下移 ${ColumnLabels[key] ?: key}",
                        size = 36.dp,
                        iconSize = 16.dp,
                        enabled = canMoveDown,
                        tint = palette.muted,
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(columnIndex, columnIndex + 1))
                        },
                    )
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(palette.stroke))
            }
            Spacer(Modifier.height(14.dp))
            BasicText("布局", style = type.style(12f, palette.muted), modifier = Modifier.padding(start = 4.dp, bottom = 6.dp))
            GfsCard(color = palette.cardHigh, shape = RoundedCornerShape(14.dp)) {
                Column(Modifier.fillMaxWidth()) {
                    SwitchRow(
                        label = "自动宽度",
                        checked = meta.layout.autoWidth,
                        onCheckedChange = { controller.dispatch(CoreCommand.SetRepoAutoWidth(it)) },
                    )
                    Box(Modifier.fillMaxWidth().padding(horizontal = 14.dp).height(1.dp).background(palette.stroke))
                    SwitchRow(
                        label = "全宽",
                        checked = meta.layout.fullWidth,
                        enabled = meta.layout.autoWidth,
                        onCheckedChange = { controller.dispatch(CoreCommand.ToggleRepoFullWidth) },
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            GfsInlineHint("info", "移动端以整行信息块展示字段；列宽动作映射为自动宽度与全宽。")
            Spacer(Modifier.height(14.dp))
            GfsButton(
                text = "恢复默认列",
                icon = "rotate-ccw",
                tone = GfsButtonTone.Secondary,
                modifier = Modifier.fillMaxWidth(),
                onClick = { controller.dispatch(CoreCommand.ResetRepoColumns) },
            )
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun SwitchRow(
    label: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    enabled: Boolean = true,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        BasicText(
            text = label,
            style = type.style(14f, if (enabled) palette.ink else palette.faint),
            modifier = Modifier.weight(1f),
        )
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            enabled = enabled,
        )
    }
}
