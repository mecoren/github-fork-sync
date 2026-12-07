package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.EffectDto
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.RowsSnapshot
import ai.githubforksync.compose.platform.copyToClipboard
import ai.githubforksync.compose.platform.openUrl
import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.ui.components.GfsToast
import com.moriafly.salt.ui.SaltTheme
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.foundation.focusable
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.key.utf16CodePoint
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

@Composable
fun DesktopShell(
    controller: AppController,
    meta: MetaSnapshot,
    rows: RowsSnapshot,
    isMaximized: Boolean,
    onMinimize: () -> Unit,
    onToggleMaximize: () -> Unit,
    onClose: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val searchFocus = remember { FocusRequester() }
    val rootFocus = remember { FocusRequester() }
    var searchFocused by remember { mutableStateOf(false) }
    val density = LocalDensity.current
    val enter = remember(meta.page) { Animatable(0f) }

    LaunchedEffect(meta.page) {
        enter.animateTo(1f, tween(GfsMotion.PAGE_ENTER_MS, easing = GfsMotion.easeOutCubic))
    }

    LaunchedEffect(controller) {
        controller.effects.collect { effect ->
            runEffect(effect, controller, searchFocus) {
                searchFocused = true
            }
        }
    }

    LaunchedEffect(Unit) {
        if (!searchFocused) {
            rootFocus.requestFocus()
        }
    }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(SaltTheme.colors.subBackground)
            .focusRequester(rootFocus)
            .focusable()
            .onPreviewKeyEvent { event ->
                if (event.type != KeyEventType.KeyDown) {
                    false
                } else {
                    handleKey(event, controller, searchFocused)
                }
            },
    ) {
        LaunchedEffect(maxWidth) {
            delay(16)
            controller.setViewportWidth(maxWidth.value.toDouble())
        }

        Row(Modifier.fillMaxSize()) {
            Nav(
                meta = meta,
                onToggleNav = { controller.dispatch(CoreCommand.ToggleNav) },
                onPage = { controller.dispatch(CoreCommand.SetPage(it)) },
                onTokenMenu = { controller.dispatch(CoreCommand.ToggleTokenMenu) },
            )
            Column(Modifier.weight(1f).fillMaxSize().background(SaltTheme.colors.subBackground)) {
                ContentTopBar(
                    meta = meta,
                    onThemeToggle = {
                        val next = if (meta.theme == "dark") "light" else "dark"
                        controller.dispatch(CoreCommand.SetTheme(next))
                    },
                    onMinimize = onMinimize,
                    onToggleMaximize = onToggleMaximize,
                    onClose = onClose,
                    isMaximized = isMaximized,
                )
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .graphicsLayer {
                            alpha = 0.4f + 0.6f * enter.value
                            translationY = with(density) {
                                (1f - enter.value) * 6.dp.toPx()
                            }
                        },
                ) {
                    when (meta.page) {
                        "tokens" -> TokensPage(controller, meta)
                        "settings" -> SettingsPage(controller, meta)
                        else -> ReposPage(
                            controller = controller,
                            meta = meta,
                            rows = rows,
                            searchFocus = searchFocus,
                            onSearchFocus = { searchFocused = it },
                        )
                    }
                }
            }
        }

        FloatingStatusBar(
            meta = meta,
            modifier = Modifier.align(Alignment.BottomCenter),
        )

        DialogOverlay(controller, meta)
        meta.toast?.let { toast ->
            GfsToast(
                toast = toast,
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = 20.dp, bottom = 42.dp),
            )
        }
        TokenMenuOverlay(controller, meta)
        TableMenuOverlay(controller, meta)
    }
}

private fun runEffect(
    effect: EffectDto,
    controller: AppController,
    searchFocus: FocusRequester,
    markSearchFocused: () -> Unit,
) {
    when (effect.kind) {
        "open_url" -> openUrl(effect.text)
        "copy_text" -> copyToClipboard(effect.text)
        "focus_search" -> {
            searchFocus.requestFocus()
            markSearchFocused()
        }
        "fit_column" -> Unit
    }
}

private fun handleKey(
    event: KeyEvent,
    controller: AppController,
    typing: Boolean,
): Boolean {
    val key = when (event.key) {
        Key.Escape -> "escape"
        Key.Spacebar -> "space"
        Key.DirectionUp -> "up"
        Key.DirectionDown -> "down"
        Key.MoveHome -> "home"
        Key.MoveEnd -> "end"
        Key.PageUp -> "pageup"
        Key.PageDown -> "pagedown"
        Key.Slash -> "/"
        else -> {
            val code = event.utf16CodePoint
            if (code in 'a'.code..'z'.code || code in '0'.code..'9'.code) {
                code.toChar().lowercaseChar().toString()
            } else {
                null
            }
        }
    } ?: return false

    return controller.handleKey(
        key = key,
        control = event.isCtrlPressed,
        shift = event.isShiftPressed,
        alt = event.isAltPressed,
        typing = typing,
    )
}
