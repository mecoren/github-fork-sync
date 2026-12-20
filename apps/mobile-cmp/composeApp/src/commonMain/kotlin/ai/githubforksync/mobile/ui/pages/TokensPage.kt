package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.TokenDto
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsInlineHint
import ai.githubforksync.mobile.ui.components.GfsMiuixTextField
import ai.githubforksync.mobile.ui.components.GfsPageScaffold
import ai.githubforksync.mobile.ui.components.GfsPill
import ai.githubforksync.mobile.ui.components.rememberPageBackdrop
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.MiuixScrollBehavior
import top.yukonga.miuix.kmp.basic.SmallTitle
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.theme.MiuixTheme

@Composable
fun TokensPage(
    controller: AppController,
    meta: MetaSnapshot,
    bottomPadding: Dp,
    actions: @Composable RowScope.() -> Unit,
) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    val scrollBehavior = MiuixScrollBehavior()
    val backdrop = rememberPageBackdrop()
    val nameField = rememberTextFieldState()
    val valueField = rememberTextFieldState()
    var revealInput by remember { mutableStateOf(false) }
    var editingId by remember { mutableStateOf<String?>(null) }

    fun resetForm() {
        editingId = null
        nameField.setTextAndPlaceCursorAtEnd("")
        valueField.setTextAndPlaceCursorAtEnd("")
        revealInput = false
    }

    GfsPageScaffold(
        title = "令牌",
        backdrop = backdrop,
        scrollBehavior = scrollBehavior,
        actions = actions,
    ) { padding ->
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .imePadding()
                .nestedScroll(scrollBehavior.nestedScrollConnection),
            contentPadding = PaddingValues(
                top = padding.calculateTopPadding() + 4.dp,
                bottom = bottomPadding,
            ),
        ) {
            item(key = "form-title") {
                SmallTitle(text = if (editingId == null) "添加 Token" else "编辑 Token")
            }
            item(key = "form") {
                GfsCard(modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Box(
                                Modifier.size(42.dp).background(palette.iconTile, RoundedCornerShape(12.dp)),
                                contentAlignment = Alignment.Center,
                            ) {
                                GfsIcon("key-round", 21.dp, palette.accent)
                            }
                            Spacer(Modifier.size(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(
                                    text = if (editingId == null) "新建访问令牌" else "修改访问令牌",
                                    style = MiuixTheme.textStyles.headline2,
                                    fontWeight = FontWeight.Medium,
                                    color = colors.onSurface,
                                )
                                Text(
                                    text = "Token 用于访问 GitHub API，仅保存在本机安全存储中。",
                                    style = MiuixTheme.textStyles.footnote1,
                                    color = colors.onSurfaceVariantSummary,
                                )
                            }
                        }
                        GfsMiuixTextField(
                            state = nameField,
                            label = "名称，例如 work",
                        )
                        GfsMiuixTextField(
                            state = valueField,
                            label = "ghp_…",
                            mono = true,
                            masked = !revealInput,
                            trailingIcon = {
                                GfsIconButton(
                                    icon = if (revealInput) "eye-off" else "eye",
                                    contentDescription = if (revealInput) "隐藏 Token" else "显示 Token",
                                    iconSize = 18.dp,
                                    tint = colors.onSurfaceVariantSummary,
                                    onClick = { revealInput = !revealInput },
                                )
                            },
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            GfsButton(
                                text = if (editingId == null) "保存 Token" else "保存修改",
                                icon = "check",
                                tone = GfsButtonTone.Primary,
                                enabled = nameField.text.isNotBlank() && valueField.text.isNotBlank(),
                                modifier = Modifier.weight(1f),
                                onClick = {
                                    val saved = controller.saveToken(
                                        nameField.text.toString(),
                                        valueField.text.toString(),
                                    )
                                    if (saved) resetForm()
                                },
                            )
                            if (editingId != null) {
                                GfsButton(
                                    text = "取消",
                                    tone = GfsButtonTone.Secondary,
                                    onClick = {
                                        controller.dispatch(CoreCommand.CancelEditToken)
                                        resetForm()
                                    },
                                )
                            }
                        }
                    }
                }
            }
            item(key = "list-title") {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(start = 28.dp, end = 28.dp, top = 8.dp, bottom = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "已保存的 Token",
                        style = MiuixTheme.textStyles.subtitle,
                        color = colors.onBackgroundVariant,
                        modifier = Modifier.weight(1f),
                    )
                    Text(
                        text = "${meta.tokens.size} 个",
                        style = MiuixTheme.textStyles.footnote2,
                        color = colors.onSurfaceVariantSummary,
                    )
                }
            }
            if (meta.tokens.isEmpty()) {
                item(key = "empty") {
                    GfsCard(modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(16.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            GfsIcon("inbox", 20.dp, colors.onSurfaceVariantSummary)
                            Text(
                                text = "还没有保存任何 Token。添加后即可加载仓库。",
                                style = MiuixTheme.textStyles.body2,
                                color = colors.onSurfaceVariantSummary,
                            )
                        }
                    }
                }
            } else {
                items(meta.tokens.size, key = { meta.tokens[it].id }) { index ->
                    val token = meta.tokens[index]
                    TokenCard(
                        token = token,
                        editing = editingId == token.id,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp),
                        onActivate = { controller.dispatch(CoreCommand.ActivateToken(token.id)) },
                        onReveal = { controller.dispatch(CoreCommand.ToggleRevealToken(token.id)) },
                        onEdit = {
                            controller.editToken(token.id)?.let { edit ->
                                editingId = edit.id
                                nameField.setTextAndPlaceCursorAtEnd(edit.name)
                                valueField.setTextAndPlaceCursorAtEnd(edit.value)
                                revealInput = true
                            }
                        },
                        onDelete = { controller.dispatch(CoreCommand.OpenDeleteToken(token.id)) },
                    )
                }
            }
            item(key = "hint") {
                GfsInlineHint(
                    "info",
                    "Token 通过系统安全存储保护的数据密钥加密，保存为应用私有目录下的 tokens.dat；明文不会写入磁盘。",
                    modifier = Modifier.padding(horizontal = 28.dp, vertical = 12.dp),
                )
            }
            item(key = "bottom-space") {
                Spacer(Modifier.height(8.dp))
            }
        }
    }
}

@Composable
private fun TokenCard(
    token: TokenDto,
    editing: Boolean,
    modifier: Modifier = Modifier,
    onActivate: () -> Unit,
    onReveal: () -> Unit,
    onEdit: () -> Unit,
    onDelete: () -> Unit,
) {
    val colors = MiuixTheme.colorScheme
    val palette = LocalGfsTheme.current.palette
    GfsCard(
        modifier = modifier.fillMaxWidth(),
        color = if (token.active) palette.selectionTint else colors.surfaceContainer,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 2.dp, top = 8.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            GfsDot(if (token.active) palette.success else colors.onSurfaceVariantActions, 8.dp)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(
                        text = token.name,
                        style = MiuixTheme.textStyles.headline2,
                        fontWeight = FontWeight.Medium,
                        color = colors.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    if (token.active) {
                        GfsPill(
                            text = "当前",
                            color = palette.accent.copy(alpha = 0.16f),
                            textColor = palette.accent,
                        )
                    }
                    if (editing) {
                        GfsPill(text = "编辑中")
                    }
                }
                Text(
                    text = if (token.revealed) token.value ?: token.masked else token.masked,
                    style = MiuixTheme.textStyles.footnote2.copy(fontFamily = androidx.compose.ui.text.font.FontFamily.Monospace),
                    color = colors.onSurfaceVariantSummary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            GfsIconButton(
                icon = "check",
                contentDescription = if (token.active) "已是当前 Token" else "设为当前",
                iconSize = 17.dp,
                enabled = !token.active,
                tint = if (token.active) palette.accent else colors.onSurfaceVariantSummary,
                onClick = onActivate,
            )
            GfsIconButton(
                icon = if (token.revealed) "eye-off" else "eye",
                contentDescription = if (token.revealed) "隐藏明文" else "显示明文",
                iconSize = 17.dp,
                tint = colors.onSurfaceVariantSummary,
                onClick = onReveal,
            )
            GfsIconButton(
                icon = "pencil",
                contentDescription = "编辑 Token",
                iconSize = 17.dp,
                tint = colors.onSurfaceVariantSummary,
                onClick = onEdit,
            )
            GfsIconButton(
                icon = "trash",
                contentDescription = "删除 Token",
                iconSize = 17.dp,
                tint = colors.error,
                onClick = onDelete,
            )
        }
    }
}
