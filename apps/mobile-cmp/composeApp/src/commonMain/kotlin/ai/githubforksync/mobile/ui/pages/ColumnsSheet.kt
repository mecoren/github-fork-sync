package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.columnMoveTarget
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.ui.components.GfsBottomSheet
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCheckbox
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsInlineHint
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme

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
    val colors = MiuixTheme.colorScheme
    val order = meta.layout.order.ifEmpty {
        listOf("name", "status", "updated", "description", "homepage")
    }
    GfsBottomSheet(
        onDismissRequest = onClose,
        title = "字段与排序",
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 560.dp)
                .verticalScroll(rememberScrollState()),
        ) {
            order.forEach { key ->
                val column = meta.columns.firstOrNull { it.key == key }
                val visible = key == "name" ||
                    (column != null && !column.hidden && key !in meta.layout.hidden)
                val move = columnMoveTarget(order, meta.layout.hidden, meta.columns, key)
                val sortActive = meta.sortKey == key
                val ascActive = sortActive && !meta.sortDescending
                val descActive = sortActive && meta.sortDescending
                val canMoveUp = move.canMoveUp
                val canMoveDown = move.canMoveDown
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
                    Text(
                        text = ColumnLabels[key] ?: column?.label ?: key,
                        style = MiuixTheme.textStyles.body1,
                        fontWeight = if (visible) FontWeight.Medium else FontWeight.Normal,
                        color = if (visible) colors.onSurface else colors.onSurfaceVariantActions,
                        modifier = Modifier.weight(1f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    GfsIconButton(
                        icon = "arrow-up",
                        contentDescription = "按${ColumnLabels[key] ?: key}升序",
                        size = 36.dp,
                        iconSize = 16.dp,
                        tint = if (ascActive) colors.primary else colors.onSurfaceVariantSummary,
                        background = if (ascActive) colors.primary.copy(alpha = 0.12f) else Color.Transparent,
                        onClick = { controller.dispatch(CoreCommand.SetSort(key, false)) },
                    )
                    GfsIconButton(
                        icon = "arrow-down",
                        contentDescription = "按${ColumnLabels[key] ?: key}降序",
                        size = 36.dp,
                        iconSize = 16.dp,
                        tint = if (descActive) colors.primary else colors.onSurfaceVariantSummary,
                        background = if (descActive) colors.primary.copy(alpha = 0.12f) else Color.Transparent,
                        onClick = { controller.dispatch(CoreCommand.SetSort(key, true)) },
                    )
                    GfsIconButton(
                        icon = "chevron-up",
                        contentDescription = "上移 ${ColumnLabels[key] ?: key}",
                        size = 36.dp,
                        iconSize = 16.dp,
                        enabled = canMoveUp,
                        tint = colors.onSurfaceVariantSummary,
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(move.fromIndex, move.upIndex))
                        },
                    )
                    GfsIconButton(
                        icon = "chevron-down",
                        contentDescription = "下移 ${ColumnLabels[key] ?: key}",
                        size = 36.dp,
                        iconSize = 16.dp,
                        enabled = canMoveDown,
                        tint = colors.onSurfaceVariantSummary,
                        onClick = {
                            controller.dispatch(CoreCommand.MoveColumn(move.fromIndex, move.downIndex))
                        },
                    )
                }
                Box(Modifier.fillMaxWidth().height(1.dp).background(colors.dividerLine))
            }
            Spacer(Modifier.height(14.dp))
            Text(
                text = "布局",
                style = MiuixTheme.textStyles.footnote1,
                color = colors.onSurfaceVariantSummary,
                modifier = Modifier.padding(start = 4.dp, bottom = 6.dp),
            )
            Card(
                modifier = Modifier.fillMaxWidth(),
                cornerRadius = 16.dp,
                insideMargin = PaddingValues(0.dp),
                colors = CardDefaults.defaultColors(color = colors.surfaceContainerHigh),
            ) {
                SwitchPreference(
                    title = "自动宽度",
                    checked = meta.layout.autoWidth,
                    onCheckedChange = { controller.dispatch(CoreCommand.SetRepoAutoWidth(it)) },
                )
                Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp).height(1.dp).background(colors.dividerLine))
                SwitchPreference(
                    title = "全宽",
                    checked = meta.layout.fullWidth,
                    enabled = meta.layout.autoWidth,
                    onCheckedChange = { controller.dispatch(CoreCommand.ToggleRepoFullWidth) },
                )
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
            Spacer(Modifier.height(8.dp))
        }
    }
}
