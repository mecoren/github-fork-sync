package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Scaffold
import top.yukonga.miuix.kmp.blur.LayerBackdrop
import top.yukonga.miuix.kmp.blur.layerBackdrop
import top.yukonga.miuix.kmp.blur.rememberLayerBackdrop
import top.yukonga.miuix.kmp.glass.GlassIconButton
import top.yukonga.miuix.kmp.glass.GlassTopAppBar
import top.yukonga.miuix.kmp.material.isRuntimeShaderSupported
import top.yukonga.miuix.kmp.theme.MiuixTheme

/** 顶栏与底栏共享的模糊采样层；运行时不支持着色器时退化为不透明栏。 */
@Composable
fun rememberPageBackdrop(): LayerBackdrop? {
    if (!isRuntimeShaderSupported()) return null
    val surface = MiuixTheme.colorScheme.surface
    return rememberLayerBackdrop(onDrawUnderlay = { drawRect(surface) })
}

/** OS4 玻璃顶栏页面骨架：大标题随内容滚动收起，内容区同时作为顶栏采样源。 */
@Composable
fun GfsPageScaffold(
    title: String,
    backdrop: LayerBackdrop?,
    scrollBehavior: top.yukonga.miuix.kmp.basic.ScrollBehavior,
    modifier: Modifier = Modifier,
    expandable: Boolean = true,
    navigationIcon: @Composable () -> Unit = {},
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable (PaddingValues) -> Unit,
) {
    val surface = MiuixTheme.colorScheme.surface
    Scaffold(
        modifier = modifier.fillMaxSize(),
        containerColor = surface,
        contentWindowInsets = WindowInsets(0, 0, 0, 0),
        topBar = {
            GlassTopAppBar(
                title = title,
                largeTitle = title,
                expandable = expandable,
                backdrop = backdrop,
                progressiveBlur = backdrop != null,
                scrollBehavior = scrollBehavior,
                defaultWindowInsetsPadding = true,
                navigationIcon = navigationIcon,
                actions = actions,
            )
        },
    ) { padding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .then(if (backdrop != null) Modifier.layerBackdrop(backdrop) else Modifier),
        ) {
            content(padding)
        }
    }
}

/** OS4 顶栏玻璃圆形按钮：未传 backdrop 时自动继承顶栏材质。 */
@Composable
fun GfsTopBarIconButton(
    icon: String,
    contentDescription: String,
    onClick: () -> Unit,
    tint: Color = MiuixTheme.colorScheme.onSurface,
) {
    GlassIconButton(
        onClick = onClick,
        inheritTopBarMaterial = true,
    ) {
        GfsIcon(
            name = icon,
            size = 24.dp,
            color = tint,
            modifier = Modifier.size(24.dp),
            contentDescription = contentDescription,
        )
    }
}
