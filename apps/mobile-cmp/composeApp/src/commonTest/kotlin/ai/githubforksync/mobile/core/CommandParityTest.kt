package ai.githubforksync.mobile.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/** 功能矩阵命令契约：与 Flutter 端共用同一套 Rust 命令与快照字段。 */
class CommandParityTest {
    private fun encode(command: CoreCommand): kotlinx.serialization.json.JsonObject =
        Json.parseToJsonElement(CoreJson.encodeToString(CoreCommand.serializer(), command)).jsonObject

    @Test
    fun repo_workspace_commands_match_rust_protocol() {
        val load = encode(CoreCommand.LoadRepos)
        assertEquals("load_repos", load["type"]?.jsonPrimitive?.content)

        val search = encode(CoreCommand.QueryChanged("rust"))
        assertEquals("query_changed", search["type"]?.jsonPrimitive?.content)
        assertEquals("rust", search["query"]?.jsonPrimitive?.content)

        val filter = encode(CoreCommand.SetFilter("behind"))
        assertEquals("set_filter", filter["type"]?.jsonPrimitive?.content)
        assertEquals("behind", filter["filter"]?.jsonPrimitive?.content)

        val onlyForks = encode(CoreCommand.SetOnlyForks(true))
        assertEquals("set_only_forks", onlyForks["type"]?.jsonPrimitive?.content)
        assertEquals(true, onlyForks["only_forks"]?.jsonPrimitive?.boolean)

        val sort = encode(CoreCommand.SetSort("updated", true))
        assertEquals("set_sort", sort["type"]?.jsonPrimitive?.content)
        assertEquals("updated", sort["key"]?.jsonPrimitive?.content)
        assertEquals(true, sort["descending"]?.jsonPrimitive?.boolean)

        val check = encode(CoreCommand.CheckStatus)
        assertEquals("check_status", check["type"]?.jsonPrimitive?.content)

        val sync = encode(CoreCommand.RequestSync)
        assertEquals("request_sync", sync["type"]?.jsonPrimitive?.content)

        val selected = encode(CoreCommand.SetSyncSelected(42L, true))
        assertEquals("set_sync_selected", selected["type"]?.jsonPrimitive?.content)
        assertEquals(42L, selected["id"]?.jsonPrimitive?.content?.toLong())
        assertEquals(true, selected["checked"]?.jsonPrimitive?.boolean)
    }

    @Test
    fun detail_and_column_commands_match_flutter_mapping() {
        val select = encode(CoreCommand.SelectDetail(7L))
        assertEquals("select_detail", select["type"]?.jsonPrimitive?.content)

        val toggleDetails = encode(CoreCommand.ToggleDetails)
        assertEquals("toggle_details", toggleDetails["type"]?.jsonPrimitive?.content)

        val toggleColumn = encode(CoreCommand.ToggleRepoColumn("description"))
        assertEquals("toggle_repo_column", toggleColumn["type"]?.jsonPrimitive?.content)
        assertEquals("description", toggleColumn["key"]?.jsonPrimitive?.content)

        val move = encode(CoreCommand.MoveColumn(2, 3))
        assertEquals("move_column", move["type"]?.jsonPrimitive?.content)
        assertEquals(2, move["from"]?.jsonPrimitive?.int)
        assertEquals(3, move["to"]?.jsonPrimitive?.int)

        val autoWidth = encode(CoreCommand.SetRepoAutoWidth(false))
        assertEquals("set_repo_auto_width", autoWidth["type"]?.jsonPrimitive?.content)
        assertEquals(false, autoWidth["value"]?.jsonPrimitive?.boolean)

        val fullWidth = encode(CoreCommand.ToggleRepoFullWidth)
        assertEquals("toggle_repo_full_width", fullWidth["type"]?.jsonPrimitive?.content)

        val reset = encode(CoreCommand.ResetRepoColumns)
        assertEquals("reset_repo_columns", reset["type"]?.jsonPrimitive?.content)

        val rowMenu = encode(CoreCommand.OpenRepoRowMenu(3, null, 0.0, 0.0))
        assertEquals("open_repo_row_menu", rowMenu["type"]?.jsonPrimitive?.content)
        assertEquals(3, rowMenu["row_index"]?.jsonPrimitive?.int)
    }

    @Test
    fun token_settings_and_dialog_commands_match_flutter_mapping() {
        val save = encode(CoreCommand.SaveToken("work", "ghp_xxx"))
        assertEquals("save_token", save["type"]?.jsonPrimitive?.content)
        assertEquals("work", save["name"]?.jsonPrimitive?.content)
        assertEquals("ghp_xxx", save["value"]?.jsonPrimitive?.content)

        val activate = encode(CoreCommand.ActivateToken("id-1"))
        assertEquals("activate_token", activate["type"]?.jsonPrimitive?.content)
        assertEquals("id-1", activate["id"]?.jsonPrimitive?.content)

        val delete = encode(CoreCommand.OpenDeleteToken("id-1"))
        assertEquals("open_delete_token", delete["type"]?.jsonPrimitive?.content)

        val confirm = encode(CoreCommand.ConfirmDialog)
        assertEquals("confirm_dialog", confirm["type"]?.jsonPrimitive?.content)

        val close = encode(CoreCommand.CloseDialog)
        assertEquals("close_dialog", close["type"]?.jsonPrimitive?.content)

        val theme = encode(CoreCommand.SetTheme("dark"))
        assertEquals("set_theme", theme["type"]?.jsonPrimitive?.content)

        val scale = encode(CoreCommand.SetFontScale(1.1))
        assertEquals("set_font_scale", scale["type"]?.jsonPrimitive?.content)

        val concurrency = encode(CoreCommand.SetConcurrency(8))
        assertEquals("set_concurrency", concurrency["type"]?.jsonPrimitive?.content)
        assertEquals(8, concurrency["amount"]?.jsonPrimitive?.int)
    }

    @Test
    fun metadata_with_columns_and_detail_decodes() {
        val json = """
            {
              "generation": 3,
              "table_revision": 4,
              "page": "repos",
              "nav_expanded": true,
              "fixture": true,
              "theme": "dark",
              "font_scale": 1.1,
              "concurrency": 8,
              "query": "sample",
              "only_forks": true,
              "filter": "behind",
              "sort_key": "name",
              "sort_descending": false,
              "loading": false,
              "checking": false,
              "syncing": false,
              "counts": {"all": 10, "behind": 3, "ahead": 1, "latest": 5, "problem": 1},
              "repo_count": 500,
              "fork_count": 416,
              "selected_count": 3,
              "visible_selected": 2,
              "all_visible_selected": false,
              "selected_ids": [1, 2, 3],
              "detail_id": 9,
              "details_shown": true,
              "details_width": 348.0,
              "tokens": [{"id": "t1", "name": "work", "masked": "ghp_••••", "active": true, "revealed": false}],
              "active_token_name": "work",
              "token_menu_open": false,
              "columns": [
                {"key": "name", "label": "名称", "description": "", "width": 280.0, "hidden": false},
                {"key": "status", "label": "状态", "description": "", "width": 130.0, "hidden": false},
                {"key": "description", "label": "描述", "description": "", "width": 240.0, "hidden": true}
              ],
              "layout": {"order": ["name", "status", "updated", "description", "homepage"], "hidden": ["description"], "auto_width": true, "full_width": false},
              "detail": {
                "id": 9, "full_name": "rust-lang/sample", "fork": true, "description": "demo",
                "html_url": "https://github.com/rust-lang/sample", "upstream_name": "upstream/sample",
                "default_branch": "main", "private": false, "stars": 7,
                "status_kind": "behind", "status_text": "落后 2 个提交", "busy_check": false, "busy_sync": false
              },
              "name_summary": "10 个仓库",
              "behind_summary": "3 落后",
              "updated_summary": "刚刚",
              "sync_summary": {"updated": 0, "latest": 0, "conflict": 0, "failed": 0},
              "view_len": 10,
              "viewport_width": 420.0,
              "table_width": 388.0
            }
        """.trimIndent()
        val meta = CoreJson.decodeFromString<MetaSnapshot>(json)
        assertEquals("dark", meta.theme)
        assertEquals(1.1, meta.fontScale)
        assertEquals(3, meta.columns.size)
        assertNotNull(meta.detail)
        assertEquals("rust-lang/sample", meta.detail.fullName)
        assertEquals(true, meta.layout.autoWidth)
        assertEquals(listOf(1L, 2L, 3L), meta.selectedIds)
        assertEquals(1, meta.tokens.size)
        assertNull(meta.dialog)
    }

    @Test
    fun dialog_and_menu_variants_decode() {
        val dialog = CoreJson.decodeFromString(
            DialogDto.serializer(),
            """{"kind":"delete_token","count":0,"token_name":"work","token_id":"t1"}""",
        )
        assertEquals("delete_token", dialog.kind)
        assertEquals("work", dialog.tokenName)

        val menu = CoreJson.decodeFromString(
            MenuDto.serializer(),
            """{"heading":"sample","open_sub":null,"items":[{"label":"同步","icon":"git-fork","checked":false,"disabled":false,"separator":false,"has_children":false}],"sub_items":[],"x":0.0,"y":0.0}""",
        )
        assertEquals("sample", menu.heading)
        assertEquals(1, menu.items.size)
        assertEquals("同步", menu.items.first().label)
        assertNull(menu.openSub)
    }

    @Test
    fun all_remaining_mobile_commands_use_rust_snake_case_tags() {
        val cases = listOf(
            CoreCommand.SetPage("tokens") to "set_page",
            CoreCommand.SetViewportWidth(360.0) to "set_viewport_width",
            CoreCommand.ClearSearch to "clear_search",
            CoreCommand.CheckSingle(11L) to "check_single",
            CoreCommand.SyncSingle(12L) to "sync_single",
            CoreCommand.SelectAllVisible(true) to "select_all_visible",
            CoreCommand.ToggleDetails to "toggle_details",
            CoreCommand.SelectDetail(13L) to "select_detail",
            CoreCommand.ActivateToken("t1") to "activate_token",
            CoreCommand.ToggleRevealToken("t1") to "toggle_reveal_token",
            CoreCommand.ToggleTokenMenu to "toggle_token_menu",
            CoreCommand.CloseTokenMenu to "close_token_menu",
            CoreCommand.EditToken("t1") to "edit_token",
            CoreCommand.CancelEditToken to "cancel_edit_token",
            CoreCommand.DeleteToken("t1") to "delete_token",
            CoreCommand.OpenDeleteToken("t1") to "open_delete_token",
            CoreCommand.MenuClick(2, true) to "menu_click",
            CoreCommand.MenuBack to "menu_back",
            CoreCommand.CloseTableMenu to "close_table_menu",
        )
        cases.forEach { (command, expectedTag) ->
            assertEquals(expectedTag, encode(command)["type"]?.jsonPrimitive?.content)
        }
        val viewport = encode(CoreCommand.SetViewportWidth(360.0))
        assertEquals(360.0, viewport["width"]?.jsonPrimitive?.content?.toDouble())
        val menuClick = encode(CoreCommand.MenuClick(2, true))
        assertEquals(2, menuClick["index"]?.jsonPrimitive?.int)
        assertEquals(true, menuClick["sub"]?.jsonPrimitive?.boolean)
        val selectAll = encode(CoreCommand.SelectAllVisible(true))
        assertEquals(true, selectAll["checked"]?.jsonPrimitive?.boolean)
    }

    @Test
    fun detail_and_submenu_payloads_decode_optional_fields() {
        val detailJson = """
            {
              "id": 9,
              "full_name": "rust-lang/sample",
              "fork": true,
              "description": "demo",
              "html_url": "https://github.com/rust-lang/sample",
              "upstream_name": "upstream/sample",
              "upstream_url": "https://github.com/upstream/sample",
              "homepage": "https://example.com",
              "homepage_label": "example.com",
              "default_branch": "main",
              "private": false,
              "language": "Rust",
              "stars": 42,
              "latest_commit": "fix: update",
              "status_kind": "problem",
              "status_text": "检查失败",
              "status_detail": "rate limit",
              "busy_check": true,
              "busy_sync": false
            }
        """.trimIndent()
        val detail = CoreJson.decodeFromString<DetailDto>(detailJson)
        assertEquals("example.com", detail.homepageLabel)
        assertEquals("fix: update", detail.latestCommit)
        assertEquals("rate limit", detail.statusDetail)
        assertTrue(detail.busyCheck)
        assertEquals(42, detail.stars)

        val menuJson = """
            {
              "heading": "sample-repo",
              "open_sub": 1,
              "items": [
                {"label": "复制", "icon": "copy.svg", "checked": false, "disabled": false,
                 "separator": false, "has_children": true}
              ],
              "sub_items": [
                {"label": "复制名称", "icon": null, "checked": true, "disabled": false,
                 "separator": false, "has_children": false},
                {"label": "", "icon": null, "checked": false, "disabled": false,
                 "separator": true, "has_children": false}
              ],
              "x": 0.0,
              "y": 0.0
            }
        """.trimIndent()
        val menu = CoreJson.decodeFromString<MenuDto>(menuJson)
        assertEquals(1, menu.openSub)
        assertEquals(2, menu.subItems.size)
        assertEquals("复制名称", menu.subItems.first().label)
        assertTrue(menu.subItems.first().checked)
        assertTrue(menu.subItems.last().separator)
    }
}
