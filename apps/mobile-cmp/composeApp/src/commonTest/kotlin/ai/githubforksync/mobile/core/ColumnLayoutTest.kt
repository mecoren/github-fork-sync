package ai.githubforksync.mobile.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class ColumnLayoutTest {
    private val allOrder = listOf("name", "status", "updated", "description", "homepage")
    private val allColumns = listOf(
        column("name"),
        column("status"),
        column("updated"),
        column("description"),
        column("homepage"),
    )

    private fun column(key: String, hidden: Boolean = false) = ColumnDto(
        key = key,
        label = key,
        description = "",
        width = 120.0,
        hidden = hidden,
    )

    @Test
    fun move_indices_match_rust_full_column_positions() {
        val status = columnMoveTarget(allOrder, emptyList(), allColumns, "status")
        assertFalse(status.canMoveUp)
        assertTrue(status.canMoveDown)
        assertEquals(2, status.fromIndex)
        assertEquals(3, status.downIndex)

        val updated = columnMoveTarget(allOrder, emptyList(), allColumns, "updated")
        assertTrue(updated.canMoveUp)
        assertTrue(updated.canMoveDown)
        assertEquals(3, updated.fromIndex)
        assertEquals(2, updated.upIndex)
        assertEquals(4, updated.downIndex)

        val homepage = columnMoveTarget(allOrder, emptyList(), allColumns, "homepage")
        assertTrue(homepage.canMoveUp)
        assertFalse(homepage.canMoveDown)
        assertEquals(5, homepage.fromIndex)
        assertEquals(4, homepage.upIndex)
    }

    @Test
    fun name_column_cannot_move() {
        val name = columnMoveTarget(allOrder, emptyList(), allColumns, "name")
        assertFalse(name.canMoveUp)
        assertFalse(name.canMoveDown)
        assertEquals(-1, name.fromIndex)
    }

    @Test
    fun hidden_columns_are_not_movable_and_do_not_shift_indices() {
        val hidden = listOf("description")
        // 与 Rust columns_dto 一致：隐藏列不进入 meta.columns。
        val visibleColumns = allColumns.filterNot { it.key == "description" }
        val updated = columnMoveTarget(allOrder, hidden, visibleColumns, "updated")
        assertEquals(3, updated.fromIndex)
        assertEquals(2, updated.upIndex)
        assertEquals(4, updated.downIndex)

        val homepage = columnMoveTarget(allOrder, hidden, visibleColumns, "homepage")
        assertTrue(homepage.canMoveUp)
        assertFalse(homepage.canMoveDown)
        assertEquals(4, homepage.fromIndex)
        assertEquals(3, homepage.upIndex)

        val hiddenTarget = columnMoveTarget(allOrder, hidden, visibleColumns, "description")
        assertFalse(hiddenTarget.canMoveUp)
        assertFalse(hiddenTarget.canMoveDown)
        assertEquals(-1, hiddenTarget.fromIndex)
    }

    @Test
    fun column_dto_marked_hidden_is_not_movable() {
        val columns = listOf(
            column("name"),
            column("status"),
            column("updated", hidden = true),
            column("description"),
            column("homepage"),
        )
        val target = columnMoveTarget(allOrder, emptyList(), columns, "updated")
        assertFalse(target.canMoveUp)
        assertFalse(target.canMoveDown)
        assertEquals(-1, target.fromIndex)
    }
}
