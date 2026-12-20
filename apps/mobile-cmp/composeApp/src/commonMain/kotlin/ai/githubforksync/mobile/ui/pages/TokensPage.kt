package ai.githubforksync.mobile.ui.pages

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.CoreCommand
import ai.githubforksync.mobile.core.MetaSnapshot
import ai.githubforksync.mobile.core.TokenDto
import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import ai.githubforksync.mobile.ui.components.GfsButton
import ai.githubforksync.mobile.ui.components.GfsButtonTone
import ai.githubforksync.mobile.ui.components.GfsCard
import ai.githubforksync.mobile.ui.components.GfsDot
import ai.githubforksync.mobile.ui.components.GfsIconButton
import ai.githubforksync.mobile.ui.components.GfsInlineHint
import ai.githubforksync.mobile.ui.components.GfsMiuixTextField
import ai.githubforksync.mobile.ui.components.GfsPill
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Composable
fun TokensPage(
    controller: AppController,
    meta: MetaSnapshot,
    bottomPadding: Dp,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var name by remember { mutableStateOf("") }
    var value by remember { mutableStateOf("") }
    var revealInput by remember { mutableStateOf(false) }
    var editingId by remember { mutableStateOf<String?>(null) }

    fun resetForm() {
        editingId = null
        name = ""
        value = ""
        revealInput = false
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .imePadding()
            .padding(PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = bottomPadding)),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BasicText(
            text = if (editingId == null) "添加 Token" else "编辑 Token",
            style = type.display(22f, palette.ink),
            modifier = Modifier.padding(start = 4.dp),
        )
        BasicText(
            text = "Token 用于访问 GitHub API，仅保存在本机安全存储中。",
            style = type.style(13f, palette.muted),
            modifier = Modifier.padding(start = 4.dp),
        )

        GfsCard(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        Modifier.size(38.dp).background(palette.iconTile, RoundedCornerShape(12.dp)),
                        contentAlignment = Alignment.Center,
                    ) {
                        GfsIcon("key-round", 19.dp, palette.accent)
                    }
                    Spacer(Modifier.size(10.dp))
                    Column(Modifier.weight(1f)) {
                        BasicText(
                            text = if (editingId == null) "新建访问令牌" else "修改访问令牌",
                            style = type.style(15f, palette.ink, weight = FontWeight.SemiBold),
                        )
                        BasicText(
                            text = "名称用于在列表中区分不同账号",
                            style = type.style(12f, palette.muted),
                        )
                    }
                }
                GfsMiuixTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = "名称，例如 work",
                )
                GfsMiuixTextField(
                    value = value,
                    onValueChange = { value = it },
                    label = "ghp_…",
                    mono = true,
                    masked = !revealInput,
                    trailingIcon = {
                        GfsIconButton(
                            icon = if (revealInput) "eye-off" else "eye",
                            contentDescription = if (revealInput) "隐藏 Token" else "显示 Token",
                            size = 36.dp,
                            iconSize = 18.dp,
                            tint = palette.muted,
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
                        enabled = name.isNotBlank() && value.isNotBlank(),
                        modifier = Modifier.weight(1f),
                        onClick = {
                            val saved = controller.saveToken(name, value)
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

        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 4.dp, top = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BasicText(
                text = "已保存的 Token",
                style = type.style(14f, palette.ink, weight = FontWeight.SemiBold),
                modifier = Modifier.weight(1f),
            )
            BasicText(
                text = "${meta.tokens.size} 个",
                style = type.style(12.5f, palette.muted),
            )
        }

        if (meta.tokens.isEmpty()) {
            GfsCard(modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    GfsIcon("inbox", 20.dp, palette.muted)
                    BasicText(
                        text = "还没有保存任何 Token。添加后即可加载仓库。",
                        style = type.style(13.5f, palette.muted),
                    )
                }
            }
        } else {
            meta.tokens.forEach { token ->
                TokenCard(
                    token = token,
                    editing = editingId == token.id,
                    onActivate = { controller.dispatch(CoreCommand.ActivateToken(token.id)) },
                    onReveal = { controller.dispatch(CoreCommand.ToggleRevealToken(token.id)) },
                    onEdit = {
                        controller.editToken(token.id)?.let { edit ->
                            editingId = edit.id
                            name = edit.name
                            value = edit.value
                            revealInput = true
                        }
                    },
                    onDelete = { controller.dispatch(CoreCommand.OpenDeleteToken(token.id)) },
                )
            }
        }

        GfsInlineHint(
            "info",
            "Token 通过系统安全存储保护的数据密钥加密，保存为应用私有目录下的 tokens.dat；明文不会写入磁盘。",
            modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp),
        )
        Spacer(Modifier.height(4.dp))
    }
}

@Composable
private fun TokenCard(
    token: TokenDto,
    editing: Boolean,
    onActivate: () -> Unit,
    onReveal: () -> Unit,
    onEdit: () -> Unit,
    onDelete: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    GfsCard(
        modifier = Modifier.fillMaxWidth(),
        color = if (token.active) palette.selectionTint else palette.card,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(start = 14.dp, end = 4.dp, top = 10.dp, bottom = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            GfsDot(if (token.active) palette.success else palette.faint, 8.dp)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    BasicText(
                        text = token.name,
                        style = type.style(15f, palette.ink, weight = FontWeight.SemiBold),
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
                BasicText(
                    text = if (token.revealed) token.value ?: token.masked else token.masked,
                    style = type.mono(12f, palette.muted),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            GfsIconButton(
                icon = "check",
                contentDescription = if (token.active) "已是当前 Token" else "设为当前",
                size = 38.dp,
                iconSize = 17.dp,
                enabled = !token.active,
                tint = if (token.active) palette.accent else palette.muted,
                onClick = onActivate,
            )
            GfsIconButton(
                icon = if (token.revealed) "eye-off" else "eye",
                contentDescription = if (token.revealed) "隐藏明文" else "显示明文",
                size = 38.dp,
                iconSize = 17.dp,
                tint = palette.muted,
                onClick = onReveal,
            )
            GfsIconButton(
                icon = "pencil",
                contentDescription = "编辑 Token",
                size = 38.dp,
                iconSize = 17.dp,
                tint = palette.muted,
                onClick = onEdit,
            )
            GfsIconButton(
                icon = "trash",
                contentDescription = "删除 Token",
                size = 38.dp,
                iconSize = 17.dp,
                tint = palette.danger,
                onClick = onDelete,
            )
        }
    }
}
