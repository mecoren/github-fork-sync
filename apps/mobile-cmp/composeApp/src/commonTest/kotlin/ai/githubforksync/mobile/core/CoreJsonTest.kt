package ai.githubforksync.mobile.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class CoreJsonTest {
    @Test
    fun commands_use_the_rust_tag_and_snake_case_fields() {
        val json = CoreJson.encodeToString(
            CoreCommand.serializer(),
            CoreCommand.SetOnlyForks(false),
        )
        val objectValue = Json.parseToJsonElement(json).jsonObject
        assertEquals("set_only_forks", objectValue["type"]?.jsonPrimitive?.content)
        assertEquals(false, objectValue["only_forks"]?.jsonPrimitive?.boolean)

        val key = CoreJson.encodeToString(
            CoreCommand.serializer(),
            CoreCommand.HandleKey("f", control = true, shift = false, alt = false, typing = true),
        )
        val keyObject = Json.parseToJsonElement(key).jsonObject
        assertEquals("handle_key", keyObject["type"]?.jsonPrimitive?.content)
        assertEquals("f", keyObject["key"]?.jsonPrimitive?.content)
        assertEquals(true, keyObject["control"]?.jsonPrimitive?.boolean)
    }

    @Test
    fun meta_snapshot_decodes_snake_case() {
        val json = """
            {
              "generation": 1,
              "table_revision": 2,
              "page": "repos",
              "nav_expanded": true,
              "fixture": true,
              "theme": "light",
              "font_scale": 1.0,
              "concurrency": 4,
              "query": "",
              "only_forks": true,
              "filter": "all",
              "sort_key": "updated",
              "sort_descending": true,
              "loading": false,
              "checking": false,
              "syncing": false,
              "counts": {"all": 3, "behind": 1, "ahead": 0, "latest": 2, "problem": 0},
              "repo_count": 3,
              "fork_count": 3,
              "selected_count": 0,
              "visible_selected": 0,
              "all_visible_selected": false,
              "details_shown": true,
              "details_width": 348.0,
              "token_menu_open": false,
              "layout": {"order": ["name"], "hidden": [], "auto_width": true, "full_width": false},
              "name_summary": "3 个仓库",
              "behind_summary": "1 落后",
              "updated_summary": "刚刚",
              "sync_summary": {"updated": 0, "latest": 0, "conflict": 0, "failed": 0},
              "view_len": 3,
              "viewport_width": 390.0,
              "table_width": 300.0
            }
        """.trimIndent()
        val meta = CoreJson.decodeFromString<MetaSnapshot>(json)
        assertEquals("3 个仓库", meta.nameSummary)
        assertNotNull(meta.layout)
        assertEquals(3, meta.repoCount)
    }

    @Test
    fun bridge_config_and_rows_decode_snake_case_payloads() {
        val configJson = CoreJson.encodeToString(
            BridgeConfig.serializer(),
            BridgeConfig(page = "tokens", theme = "dark", fixture = true, viewportWidth = 390.0),
        )
        val configObject = Json.parseToJsonElement(configJson).jsonObject
        assertEquals("tokens", configObject["page"]?.jsonPrimitive?.content)
        assertEquals("dark", configObject["theme"]?.jsonPrimitive?.content)
        assertEquals(true, configObject["fixture"]?.jsonPrimitive?.boolean)
        assertEquals(390.0, configObject["viewport_width"]?.jsonPrimitive?.content?.toDouble())

        val rows = CoreJson.decodeFromString<RowsSnapshot>(
            """
            {
              "table_revision": 7,
              "rows": [{
                "id": 42, "fork": true, "name": "sample-repo-001", "owner": "rust-lang",
                "description": "demo", "status_text": "落后 2 个提交", "status_kind": "behind",
                "updated": "1 小时前", "homepage_label": "example.com",
                "homepage_url": "https://example.com"
              }]
            }
            """.trimIndent(),
        )
        assertEquals(7L, rows.tableRevision)
        assertEquals(1, rows.rows.size)
        assertEquals(42L, rows.rows.first().id)
        assertEquals("rust-lang", rows.rows.first().owner)
        assertEquals("behind", rows.rows.first().statusKind)
    }

    @Test
    fun token_and_effect_payloads_decode() {
        val token = CoreJson.decodeFromString<TokenDto>(
            """{"id":"t1","name":"work","masked":"ghp_••••","active":true,"revealed":true,"value":"ghp_secret"}""",
        )
        assertEquals("ghp_secret", token.value)
        assertEquals(true, token.active)
        val edit = CoreJson.decodeFromString<TokenEditDto>("""{"id":"t1","name":"work","value":"ghp_x"}""")
        assertEquals("ghp_x", edit.value)
        val effect = CoreJson.decodeFromString<EffectDto>("""{"kind":"focus_search","text":""}""")
        assertEquals("focus_search", effect.kind)
        val bounds = CoreJson.decodeFromString<WindowBoundsDto>(
            """{"x":10.0,"y":20.0,"width":390.0,"height":844.0,"maximized":false}""",
        )
        assertEquals(390.0, bounds.width)
    }
}
