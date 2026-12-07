package ai.githubforksync.compose.core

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
}
