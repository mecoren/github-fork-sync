package ai.githubforksync.mobile.core

/**
 * 移动端字段面板的列移动映射。
 *
 * Rust `move_column(from, to)` 使用完整表格列索引：`select` 为 0、`name` 为 1、
 * 其余可见可移动列从 2 开始；隐藏列不会出现在 `meta.columns` 中。因此必须按
 * `layout.order` 过滤出可见列后重新计算索引，不能直接用 `meta.columns` 的下标。
 */
data class ColumnMoveTarget(
    val canMoveUp: Boolean,
    val canMoveDown: Boolean,
    val fromIndex: Int,
    val upIndex: Int,
    val downIndex: Int,
)

fun columnMoveTarget(
    order: List<String>,
    hidden: List<String>,
    columns: List<ColumnDto>,
    key: String,
): ColumnMoveTarget {
    if (key == "name") {
        return ColumnMoveTarget(false, false, -1, -1, -1)
    }
    val hiddenSet = hidden.toSet()
    val columnByKey = columns.associateBy { it.key }
    val visibleMovable = order.filter { field ->
        field != "name" &&
            field !in hiddenSet &&
            columnByKey[field]?.hidden != true &&
            field in columnByKey
    }
    val position = visibleMovable.indexOf(key)
    if (position < 0) {
        return ColumnMoveTarget(false, false, -1, -1, -1)
    }
    val from = position + 2
    return ColumnMoveTarget(
        canMoveUp = position > 0,
        canMoveDown = position < visibleMovable.lastIndex,
        fromIndex = from,
        upIndex = from - 1,
        downIndex = from + 1,
    )
}
