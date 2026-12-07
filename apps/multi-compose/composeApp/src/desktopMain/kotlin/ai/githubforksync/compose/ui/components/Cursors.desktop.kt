package ai.githubforksync.compose.ui.components

import androidx.compose.ui.input.pointer.PointerIcon
import java.awt.Cursor

actual fun resizeHorizontalCursor(): PointerIcon =
    PointerIcon(Cursor.getPredefinedCursor(Cursor.E_RESIZE_CURSOR))
