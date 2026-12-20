package ai.githubforksync.mobile.theme

import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Icon
import top.yukonga.miuix.kmp.icon.MiuixIcons
import top.yukonga.miuix.kmp.icon.symbol.AddWindow
import top.yukonga.miuix.kmp.icon.symbol.AppSettings
import top.yukonga.miuix.kmp.icon.symbol.ArrowDown
import top.yukonga.miuix.kmp.icon.symbol.Background
import top.yukonga.miuix.kmp.icon.symbol.Book
import top.yukonga.miuix.kmp.icon.symbol.CallOutMenu
import top.yukonga.miuix.kmp.icon.symbol.ChevronBackward
import top.yukonga.miuix.kmp.icon.symbol.ChevronForward
import top.yukonga.miuix.kmp.icon.symbol.Close1
import top.yukonga.miuix.kmp.icon.symbol.CloseSetCircleBottom
import top.yukonga.miuix.kmp.icon.symbol.Copy
import top.yukonga.miuix.kmp.icon.symbol.Custom
import top.yukonga.miuix.kmp.icon.symbol.Delete
import top.yukonga.miuix.kmp.icon.symbol.Desktop
import top.yukonga.miuix.kmp.icon.symbol.DisplayBrightness
import top.yukonga.miuix.kmp.icon.symbol.Edit
import top.yukonga.miuix.kmp.icon.symbol.Error1
import top.yukonga.miuix.kmp.icon.symbol.Forward
import top.yukonga.miuix.kmp.icon.symbol.FullScreen
import top.yukonga.miuix.kmp.icon.symbol.Hide
import top.yukonga.miuix.kmp.icon.symbol.HighlighterPen
import top.yukonga.miuix.kmp.icon.symbol.HtmlViewer
import top.yukonga.miuix.kmp.icon.symbol.Info
import top.yukonga.miuix.kmp.icon.symbol.Key
import top.yukonga.miuix.kmp.icon.symbol.Link
import top.yukonga.miuix.kmp.icon.symbol.ListView
import top.yukonga.miuix.kmp.icon.symbol.Menu
import top.yukonga.miuix.kmp.icon.symbol.Merge
import top.yukonga.miuix.kmp.icon.symbol.NoContent
import top.yukonga.miuix.kmp.icon.symbol.Ok
import top.yukonga.miuix.kmp.icon.symbol.Processor
import top.yukonga.miuix.kmp.icon.symbol.Refresh
import top.yukonga.miuix.kmp.icon.symbol.Remove1
import top.yukonga.miuix.kmp.icon.symbol.Rename
import top.yukonga.miuix.kmp.icon.symbol.Reset
import top.yukonga.miuix.kmp.icon.symbol.Search
import top.yukonga.miuix.kmp.icon.symbol.SelectAll
import top.yukonga.miuix.kmp.icon.symbol.Show
import top.yukonga.miuix.kmp.icon.symbol.Sidebar
import top.yukonga.miuix.kmp.icon.symbol.SmallWindow
import top.yukonga.miuix.kmp.icon.symbol.Sort1
import top.yukonga.miuix.kmp.icon.symbol.Sort2
import top.yukonga.miuix.kmp.icon.symbol.SoundVibration
import top.yukonga.miuix.kmp.icon.symbol.Theme
import top.yukonga.miuix.kmp.icon.symbol.Tune
import top.yukonga.miuix.kmp.symbol.toImageVector

/** 全部图标来自 Miuix 变量符号库，统一使用 28dp 默认画布以匹配系统设置图标尺寸。 */
private object MiuixIconVectors {
    val appSettings by vector { MiuixIcons.Symbol.AppSettings }
    val arrowDown by vector { MiuixIcons.Symbol.ArrowDown }
    val background by vector { MiuixIcons.Symbol.Background }
    val book by vector { MiuixIcons.Symbol.Book }
    val callOutMenu by vector { MiuixIcons.Symbol.CallOutMenu }
    val chevronBackward by vector { MiuixIcons.Symbol.ChevronBackward }
    val chevronForward by vector { MiuixIcons.Symbol.ChevronForward }
    val close1 by vector { MiuixIcons.Symbol.Close1 }
    val closeSetCircleBottom by vector { MiuixIcons.Symbol.CloseSetCircleBottom }
    val copy by vector { MiuixIcons.Symbol.Copy }
    val custom by vector { MiuixIcons.Symbol.Custom }
    val delete by vector { MiuixIcons.Symbol.Delete }
    val desktop by vector { MiuixIcons.Symbol.Desktop }
    val displayBrightness by vector { MiuixIcons.Symbol.DisplayBrightness }
    val edit by vector { MiuixIcons.Symbol.Edit }
    val error1 by vector { MiuixIcons.Symbol.Error1 }
    val forward by vector { MiuixIcons.Symbol.Forward }
    val fullScreen by vector { MiuixIcons.Symbol.FullScreen }
    val hide by vector { MiuixIcons.Symbol.Hide }
    val highlighterPen by vector { MiuixIcons.Symbol.HighlighterPen }
    val htmlViewer by vector { MiuixIcons.Symbol.HtmlViewer }
    val info by vector { MiuixIcons.Symbol.Info }
    val key by vector { MiuixIcons.Symbol.Key }
    val link by vector { MiuixIcons.Symbol.Link }
    val listView by vector { MiuixIcons.Symbol.ListView }
    val menu by vector { MiuixIcons.Symbol.Menu }
    val merge by vector { MiuixIcons.Symbol.Merge }
    val noContent by vector { MiuixIcons.Symbol.NoContent }
    val ok by vector { MiuixIcons.Symbol.Ok }
    val processor by vector { MiuixIcons.Symbol.Processor }
    val refresh by vector { MiuixIcons.Symbol.Refresh }
    val remove1 by vector { MiuixIcons.Symbol.Remove1 }
    val rename by vector { MiuixIcons.Symbol.Rename }
    val reset by vector { MiuixIcons.Symbol.Reset }
    val search by vector { MiuixIcons.Symbol.Search }
    val selectAll by vector { MiuixIcons.Symbol.SelectAll }
    val show by vector { MiuixIcons.Symbol.Show }
    val sidebar by vector { MiuixIcons.Symbol.Sidebar }
    val smallWindow by vector { MiuixIcons.Symbol.SmallWindow }
    val sort1 by vector { MiuixIcons.Symbol.Sort1 }
    val sort2 by vector { MiuixIcons.Symbol.Sort2 }
    val soundVibration by vector { MiuixIcons.Symbol.SoundVibration }
    val theme by vector { MiuixIcons.Symbol.Theme }
    val tune by vector { MiuixIcons.Symbol.Tune }
    val addWindow by vector { MiuixIcons.Symbol.AddWindow }

    private fun vector(symbol: () -> top.yukonga.miuix.kmp.symbol.VariableSymbol): Lazy<ImageVector> =
        lazy { symbol().toImageVector(defaultSize = 28.dp) }
}

private val GfsIconVectors: Map<String, ImageVector> by lazy {
    mapOf(
        "git-fork" to MiuixIconVectors.merge,
        "search" to MiuixIconVectors.search,
        "contrast" to MiuixIconVectors.displayBrightness,
        "window-minimize" to MiuixIconVectors.remove1,
        "window-maximize" to MiuixIconVectors.fullScreen,
        "window-restore" to MiuixIconVectors.smallWindow,
        "window-close" to MiuixIconVectors.close1,
        "key-round" to MiuixIconVectors.key,
        "settings" to MiuixIconVectors.appSettings,
        "menu" to MiuixIconVectors.menu,
        "list" to MiuixIconVectors.listView,
        "arrow-down" to MiuixIconVectors.arrowDown,
        "arrow-up" to MiuixIconVectors.arrowDown,
        "check" to MiuixIconVectors.ok,
        "circle-alert" to MiuixIconVectors.error1,
        "panel-right" to MiuixIconVectors.sidebar,
        "book" to MiuixIconVectors.book,
        "chevron-down" to MiuixIconVectors.chevronForward,
        "chevron-up" to MiuixIconVectors.chevronForward,
        "chevron-left" to MiuixIconVectors.chevronBackward,
        "chevron-right" to MiuixIconVectors.chevronForward,
        "callout-menu" to MiuixIconVectors.callOutMenu,
        "inbox" to MiuixIconVectors.noContent,
        "check-check" to MiuixIconVectors.selectAll,
        "sort-ascending" to MiuixIconVectors.sort1,
        "sort-descending" to MiuixIconVectors.sort2,
        "move-horizontal" to MiuixIconVectors.tune,
        "columns-3" to MiuixIconVectors.listView,
        "rotate-ccw" to MiuixIconVectors.reset,
        "copy" to MiuixIconVectors.copy,
        "square-arrow-out-up-right" to MiuixIconVectors.forward,
        "eye" to MiuixIconVectors.show,
        "eye-off" to MiuixIconVectors.hide,
        "triangle-alert" to MiuixIconVectors.error1,
        "info" to MiuixIconVectors.info,
        "circle-check" to MiuixIconVectors.ok,
        "circle-x" to MiuixIconVectors.closeSetCircleBottom,
        "pencil" to MiuixIconVectors.edit,
        "trash" to MiuixIconVectors.delete,
        "monitor" to MiuixIconVectors.desktop,
        "sun" to MiuixIconVectors.displayBrightness,
        "moon" to MiuixIconVectors.displayBrightness,
        "refresh-cw" to MiuixIconVectors.refresh,
        "theme" to MiuixIconVectors.theme,
        "rename" to MiuixIconVectors.rename,
        "processor" to MiuixIconVectors.processor,
        "highlighter-pen" to MiuixIconVectors.highlighterPen,
        "custom" to MiuixIconVectors.custom,
        "display-brightness" to MiuixIconVectors.displayBrightness,
        "background" to MiuixIconVectors.background,
        "sound-vibration" to MiuixIconVectors.soundVibration,
        "link" to MiuixIconVectors.link,
        "html-viewer" to MiuixIconVectors.htmlViewer,
    )
}

fun gfsIconVector(name: String): ImageVector =
    GfsIconVectors[name] ?: MiuixIconVectors.info

private val GfsIconRotations: Map<String, Float> = mapOf(
    "arrow-up" to 180f,
    "chevron-up" to -90f,
    "chevron-down" to 90f,
)

@Composable
fun GfsIcon(
    name: String,
    size: Dp,
    color: Color,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
) {
    val vector = remember(name) { gfsIconVector(name) }
    val rotation = GfsIconRotations[name] ?: 0f
    Icon(
        imageVector = vector,
        contentDescription = contentDescription,
        modifier = modifier
            .size(size)
            .then(
                if (rotation != 0f) {
                    Modifier.graphicsLayer { rotationZ = rotation }
                } else {
                    Modifier
                },
            ),
        tint = color,
    )
}
