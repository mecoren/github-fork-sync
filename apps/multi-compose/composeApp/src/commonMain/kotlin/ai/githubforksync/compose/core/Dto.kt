package ai.githubforksync.compose.core

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNamingStrategy

/**
 * 启动配置。桌面端不传路径/密钥时由 Rust 使用平台默认目录与 DPAPI；
 * Android 传入沙盒路径与 32 字节 AES 密钥。
 */
@Serializable
data class BridgeConfig(
    val settingsPath: String? = null,
    val vaultPath: String? = null,
    val logDir: String? = null,
    val vaultKey: List<Int> = emptyList(),
    val page: String = "repos",
    val theme: String? = null,
    val fixture: Boolean = false,
    val viewportWidth: Double = 1180.0,
)

@Serializable
data class MetaSnapshot(
    val generation: Long,
    val tableRevision: Long,
    val page: String,
    val navExpanded: Boolean,
    val fixture: Boolean,
    val theme: String,
    val fontScale: Double,
    val concurrency: Int,
    val query: String,
    val onlyForks: Boolean,
    val filter: String,
    val sortKey: String,
    val sortDescending: Boolean,
    val loading: Boolean,
    val checking: Boolean,
    val syncing: Boolean,
    val progress: ProgressDto? = null,
    val counts: CountsDto,
    val repoCount: Int,
    val forkCount: Int,
    val selectedCount: Int,
    val visibleSelected: Int,
    val allVisibleSelected: Boolean,
    val selectedIds: List<Long> = emptyList(),
    val detailId: Long? = null,
    val detailsShown: Boolean,
    val detailsWidth: Double,
    val tokens: List<TokenDto> = emptyList(),
    val activeTokenName: String? = null,
    val editingToken: String? = null,
    val revealedToken: String? = null,
    val tokenMenuOpen: Boolean,
    val dialog: DialogDto? = null,
    val toast: ToastDto? = null,
    val menu: MenuDto? = null,
    val columns: List<ColumnDto> = emptyList(),
    val layout: LayoutDto,
    val detail: DetailDto? = null,
    val nameSummary: String,
    val behindSummary: String,
    val updatedSummary: String,
    val syncSummary: SyncSummaryDto,
    val viewLen: Int,
    val viewportWidth: Double,
    val tableWidth: Double,
)

@Serializable
data class RowsSnapshot(
    val tableRevision: Long,
    val rows: List<RowDto> = emptyList(),
)

@Serializable
data class ProgressDto(
    val phase: String,
    val done: Int,
    val total: Int,
)

@Serializable
data class CountsDto(
    val all: Int,
    val behind: Int,
    val ahead: Int,
    val latest: Int,
    val problem: Int,
)

@Serializable
data class SyncSummaryDto(
    val updated: Int,
    val latest: Int,
    val conflict: Int,
    val failed: Int,
)

@Serializable
data class RowDto(
    val id: Long,
    val fork: Boolean,
    val name: String,
    val owner: String,
    val description: String? = null,
    val statusText: String,
    val statusKind: String,
    val updated: String,
    val homepageLabel: String? = null,
    val homepageUrl: String? = null,
)

@Serializable
data class ColumnDto(
    val key: String,
    val label: String,
    val description: String,
    val width: Double,
    val hidden: Boolean,
)

@Serializable
data class LayoutDto(
    val order: List<String>,
    val hidden: List<String>,
    val autoWidth: Boolean,
    val fullWidth: Boolean,
)

@Serializable
data class TokenDto(
    val id: String,
    val name: String,
    val masked: String,
    val active: Boolean,
    val revealed: Boolean,
    val value: String? = null,
)

@Serializable
data class TokenEditDto(
    val id: String,
    val name: String,
    val value: String,
)

@Serializable
data class DetailDto(
    val id: Long,
    val fullName: String,
    val fork: Boolean,
    val description: String,
    val htmlUrl: String,
    val upstreamName: String? = null,
    val upstreamUrl: String? = null,
    val homepage: String? = null,
    val homepageLabel: String? = null,
    val defaultBranch: String,
    val private: Boolean,
    val language: String? = null,
    val stars: Int,
    val latestCommit: String? = null,
    val statusKind: String,
    val statusText: String,
    val statusDetail: String? = null,
    val busyCheck: Boolean,
    val busySync: Boolean,
)

@Serializable
data class DialogDto(
    val kind: String,
    val count: Int,
    val tokenName: String? = null,
    val tokenId: String? = null,
)

@Serializable
data class ToastDto(
    val id: Long,
    val kind: String,
    val text: String,
    val remainingMs: Int,
)

@Serializable
data class MenuDto(
    val heading: String,
    val items: List<MenuItemDto> = emptyList(),
    val openSub: Int? = null,
    val subItems: List<MenuItemDto> = emptyList(),
    val x: Double,
    val y: Double,
)

@Serializable
data class MenuItemDto(
    val label: String,
    val icon: String? = null,
    val checked: Boolean,
    val disabled: Boolean,
    val separator: Boolean,
    val hint: String? = null,
    val hasChildren: Boolean,
)

@Serializable
data class EffectDto(
    val kind: String,
    val text: String,
)

@Serializable
data class WindowBoundsDto(
    val x: Double,
    val y: Double,
    val width: Double,
    val height: Double,
    val maximized: Boolean,
)

@Serializable
data class PageDto(
    val key: String,
    val label: String,
    val icon: String,
)

@Serializable
data class AppConfigView(
    val version: String,
    val pages: List<PageDto> = emptyList(),
)

/** Rust `gfs-bridge::Command` 的 Kotlin 镜像。 */
@Serializable
sealed interface CoreCommand {
    @Serializable
    @SerialName("set_page")
    data class SetPage(val page: String) : CoreCommand

    @Serializable
    @SerialName("toggle_nav")
    data object ToggleNav : CoreCommand

    @Serializable
    @SerialName("set_theme")
    data class SetTheme(val theme: String) : CoreCommand

    @Serializable
    @SerialName("set_font_scale")
    data class SetFontScale(val scale: Double) : CoreCommand

    @Serializable
    @SerialName("set_concurrency")
    data class SetConcurrency(val amount: Int) : CoreCommand

    @Serializable
    @SerialName("set_viewport_width")
    data class SetViewportWidth(val width: Double) : CoreCommand

    @Serializable
    @SerialName("query_changed")
    data class QueryChanged(val query: String) : CoreCommand

    @Serializable
    @SerialName("clear_search")
    data object ClearSearch : CoreCommand

    @Serializable
    @SerialName("set_only_forks")
    data class SetOnlyForks(val onlyForks: Boolean) : CoreCommand

    @Serializable
    @SerialName("set_filter")
    data class SetFilter(val filter: String) : CoreCommand

    @Serializable
    @SerialName("set_sort")
    data class SetSort(val key: String, val descending: Boolean) : CoreCommand

    @Serializable
    @SerialName("load_repos")
    data object LoadRepos : CoreCommand

    @Serializable
    @SerialName("check_status")
    data object CheckStatus : CoreCommand

    @Serializable
    @SerialName("check_single")
    data class CheckSingle(val id: Long) : CoreCommand

    @Serializable
    @SerialName("request_sync")
    data object RequestSync : CoreCommand

    @Serializable
    @SerialName("sync_single")
    data class SyncSingle(val id: Long) : CoreCommand

    @Serializable
    @SerialName("set_sync_selected")
    data class SetSyncSelected(val id: Long, val checked: Boolean) : CoreCommand

    @Serializable
    @SerialName("select_all_visible")
    data class SelectAllVisible(val checked: Boolean) : CoreCommand

    @Serializable
    @SerialName("toggle_details")
    data object ToggleDetails : CoreCommand

    @Serializable
    @SerialName("begin_details_drag")
    data class BeginDetailsDrag(val x: Double) : CoreCommand

    @Serializable
    @SerialName("drag_details")
    data class DragDetails(val x: Double) : CoreCommand

    @Serializable
    @SerialName("end_details_drag")
    data object EndDetailsDrag : CoreCommand

    @Serializable
    @SerialName("reset_details_width")
    data object ResetDetailsWidth : CoreCommand

    @Serializable
    @SerialName("select_detail")
    data class SelectDetail(val id: Long) : CoreCommand

    @Serializable
    @SerialName("show_detail")
    data class ShowDetail(val id: Long) : CoreCommand

    @Serializable
    @SerialName("move_detail")
    data class MoveDetail(val delta: Int) : CoreCommand

    @Serializable
    @SerialName("select_detail_edge")
    data class SelectDetailEdge(val last: Boolean) : CoreCommand

    @Serializable
    @SerialName("copy_detail")
    data class CopyDetail(val details: Boolean) : CoreCommand

    @Serializable
    @SerialName("toggle_repo_column")
    data class ToggleRepoColumn(val key: String) : CoreCommand

    @Serializable
    @SerialName("set_repo_auto_width")
    data class SetRepoAutoWidth(val value: Boolean) : CoreCommand

    @Serializable
    @SerialName("toggle_repo_full_width")
    data object ToggleRepoFullWidth : CoreCommand

    @Serializable
    @SerialName("reset_repo_columns")
    data object ResetRepoColumns : CoreCommand

    @Serializable
    @SerialName("move_column")
    data class MoveColumn(val from: Int, val to: Int) : CoreCommand

    @Serializable
    @SerialName("set_column_width")
    data class SetColumnWidth(val key: String, val width: Double) : CoreCommand

    @Serializable
    @SerialName("apply_column_widths")
    data class ApplyColumnWidths(val widths: List<Double>) : CoreCommand

    @Serializable
    @SerialName("open_repo_header_menu")
    data class OpenRepoHeaderMenu(val key: String, val x: Double, val y: Double) : CoreCommand

    @Serializable
    @SerialName("open_repo_row_menu")
    data class OpenRepoRowMenu(
        val rowIndex: Int,
        val column: String? = null,
        val x: Double,
        val y: Double,
    ) : CoreCommand

    @Serializable
    @SerialName("table_menu_hover")
    data class TableMenuHover(val index: Int, val sub: Boolean) : CoreCommand

    @Serializable
    @SerialName("menu_click")
    data class MenuClick(val index: Int, val sub: Boolean) : CoreCommand

    @Serializable
    @SerialName("close_table_menu")
    data object CloseTableMenu : CoreCommand

    @Serializable
    @SerialName("menu_back")
    data object MenuBack : CoreCommand

    @Serializable
    @SerialName("save_token")
    data class SaveToken(val name: String, val value: String) : CoreCommand

    @Serializable
    @SerialName("edit_token")
    data class EditToken(val id: String) : CoreCommand

    @Serializable
    @SerialName("cancel_edit_token")
    data object CancelEditToken : CoreCommand

    @Serializable
    @SerialName("toggle_reveal_token")
    data class ToggleRevealToken(val id: String) : CoreCommand

    @Serializable
    @SerialName("activate_token")
    data class ActivateToken(val id: String) : CoreCommand

    @Serializable
    @SerialName("toggle_token_menu")
    data object ToggleTokenMenu : CoreCommand

    @Serializable
    @SerialName("close_token_menu")
    data object CloseTokenMenu : CoreCommand

    @Serializable
    @SerialName("open_delete_token")
    data class OpenDeleteToken(val id: String) : CoreCommand

    @Serializable
    @SerialName("delete_token")
    data class DeleteToken(val id: String) : CoreCommand

    @Serializable
    @SerialName("confirm_dialog")
    data object ConfirmDialog : CoreCommand

    @Serializable
    @SerialName("close_dialog")
    data object CloseDialog : CoreCommand

    @Serializable
    @SerialName("handle_key")
    data class HandleKey(
        val key: String,
        val control: Boolean,
        val shift: Boolean,
        val alt: Boolean,
        val typing: Boolean,
    ) : CoreCommand

    @Serializable
    @SerialName("save_window_bounds")
    data class SaveWindowBounds(
        val x: Double,
        val y: Double,
        val width: Double,
        val height: Double,
        val maximized: Boolean,
    ) : CoreCommand
}

@OptIn(ExperimentalSerializationApi::class)
internal val CoreJson = Json {
    ignoreUnknownKeys = true
    namingStrategy = JsonNamingStrategy.SnakeCase
    classDiscriminator = "type"
    encodeDefaults = true
}
