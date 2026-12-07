package ai.githubforksync.compose.layout

enum class GfsLayoutClass { Compact, Medium, Expanded }

fun gfsLayoutClass(widthDp: Float): GfsLayoutClass = when {
    widthDp >= 980f -> GfsLayoutClass.Expanded
    widthDp >= 600f -> GfsLayoutClass.Medium
    else -> GfsLayoutClass.Compact
}
