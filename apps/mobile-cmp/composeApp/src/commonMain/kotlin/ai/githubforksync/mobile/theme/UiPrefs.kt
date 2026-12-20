package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color

/** 仅移动端本地保存的外观偏好；主题模式、字号与并发仍由共享 Rust 状态持久化。 */
data class UiPrefs(
    val dynamicColor: Boolean = false,
    val pureBlack: Boolean = false,
    val themeColor: Int = 0,
    val customColor: Long = 0L,
    val paletteStyle: Int = 0,
    val bottomBarHaptics: Boolean = false,
)

/** 与主题色下拉索引一一对应：0 为默认，1..18 为内置色，19 为自定义。 */
val SeedColors: List<Long> = listOf(
    0xFF6650A4,
    0xFFF44336,
    0xFFE91E63,
    0xFF9C27B0,
    0xFF3F51B5,
    0xFF2196F3,
    0xFF03A9F4,
    0xFF00BCD4,
    0xFF009688,
    0xFF4FAF50,
    0xFF8BC3A4,
    0xFFCDDC39,
    0xFFFFEB3B,
    0xFFFFC107,
    0xFFFF9800,
    0xFFFF5722,
    0xFF795548,
    0xFF607D8F,
    0xFFFF9CA8,
)

const val DefaultSeedColor: Long = 0xFF6650A4
const val CustomThemeColorIndex: Int = 19

val ThemeColorLabels: List<String> = listOf(
    "默认",
    "红色",
    "粉色",
    "紫色",
    "靛蓝",
    "蓝色",
    "浅蓝",
    "青色",
    "蓝绿",
    "绿色",
    "浅绿",
    "酸橙",
    "黄色",
    "琥珀",
    "橙色",
    "深橙",
    "棕色",
    "蓝灰",
    "樱花",
    "自定义",
)

val PaletteStyleLabels: List<String> = listOf(
    "色调聚焦",
    "中性",
    "鲜艳",
    "表现力",
    "彩虹",
    "水果沙拉",
    "单色",
    "忠实",
    "内容",
)

fun UiPrefs.seedColor(): Color = when (themeColor) {
    CustomThemeColorIndex -> Color(if (customColor == 0L) DefaultSeedColor else customColor)
    else -> SeedColors.getOrNull(themeColor)?.let { Color(it) } ?: Color(DefaultSeedColor)
}

/** 自定义颜色输入框的初始值：未保存过自定义颜色时为空。 */
fun UiPrefs.customColorHex(): String {
    val value = customColor and 0xFFFFFF
    if (themeColor != CustomThemeColorIndex || customColor == 0L) return ""
    val digits = "0123456789ABCDEF"
    return buildString(6) {
        for (shift in intArrayOf(20, 16, 12, 8, 4, 0)) {
            append(digits[((value shr shift) and 0xF).toInt()])
        }
    }
}

expect fun loadUiPrefs(): UiPrefs

expect fun saveUiPrefs(prefs: UiPrefs)
