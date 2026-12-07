package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.CoreCommand
import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.core.TokenDto
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsButton
import ai.githubforksync.compose.ui.components.GfsCard
import ai.githubforksync.compose.ui.components.GfsDot
import ai.githubforksync.compose.ui.components.GfsIconButton
import ai.githubforksync.compose.ui.components.GfsPageHeader
import ai.githubforksync.compose.ui.components.GfsTextField
import ai.githubforksync.compose.ui.components.GfsTone
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.unit.dp

@Composable
fun TokensPage(controller: AppController, meta: MetaSnapshot) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var name by remember { mutableStateOf("") }
    var value by remember { mutableStateOf("") }
    var editingId by remember { mutableStateOf<String?>(null) }

    Column(
        Modifier.fillMaxSize().padding(
            start = GfsMetrics.PAGE_PADDING.dp,
            end = GfsMetrics.PAGE_PADDING.dp,
            top = GfsMetrics.PAGE_PADDING.dp,
            bottom = 96.dp,
        ),
    ) {
        GfsPageHeader(
            title = "令牌",
            subtitle = "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
        )
        Spacer(Modifier.height(12.dp))

        Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GfsCard {
                Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        GfsIcon(name = "key-round", size = 20.dp, color = palette.accent)
                        BasicText(
                            text = if (editingId == null) "添加 Token" else "编辑 Token",
                            style = type.style(13f, palette.ink),
                        )
                    }
                    Spacer(Modifier.height(12.dp))
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        GfsTextField(
                            value = name,
                            onValueChange = { name = it },
                            placeholder = "名称（例如 work）",
                            modifier = Modifier.width(240.dp),
                        )
                        GfsTextField(
                            value = value,
                            onValueChange = { value = it },
                            placeholder = "ghp_…",
                            modifier = Modifier.weight(1f),
                            monospace = true,
                            masked = true,
                        )
                        GfsButton(
                            text = if (editingId == null) "保存 Token" else "保存修改",
                            tone = GfsTone.Accent,
                            enabled = name.isNotBlank() && value.isNotBlank(),
                            onClick = {
                                if (controller.saveToken(name, value)) {
                                    name = ""
                                    value = ""
                                    editingId = null
                                }
                            },
                        )
                        if (editingId != null) {
                            GfsButton(
                                text = "取消",
                                tone = GfsTone.Plain,
                                onClick = {
                                    controller.dispatch(CoreCommand.CancelEditToken)
                                    name = ""
                                    value = ""
                                    editingId = null
                                },
                            )
                        }
                    }
                    Spacer(Modifier.height(6.dp))
                    BasicText(
                        text = "Token 只保存在本机；需要 repo 权限才能读取仓库并同步 Fork。",
                        style = type.style(11.5f, palette.muted),
                    )
                }
            }

            BasicText(
                text = "已保存的 Token（${meta.tokens.size}）",
                style = type.style(12f, palette.muted),
            )

            if (meta.tokens.isEmpty()) {
                BasicText(
                    text = "还没有保存任何 Token。",
                    style = type.style(12.5f, palette.muted),
                )
            } else {
                meta.tokens.forEach { token ->
                    TokenCard(
                        token = token,
                        editing = token.id == meta.editingToken,
                        onActivate = { controller.dispatch(CoreCommand.ActivateToken(token.id)) },
                        onReveal = { controller.dispatch(CoreCommand.ToggleRevealToken(token.id)) },
                        onEdit = {
                            controller.editToken(token.id)?.let { edit ->
                                editingId = edit.id
                                name = edit.name
                                value = edit.value
                            }
                        },
                        onDelete = {
                            controller.dispatch(CoreCommand.OpenDeleteToken(token.id))
                        },
                    )
                }
            }

            GfsCard {
                Column(Modifier.fillMaxWidth().padding(12.dp)) {
                    BasicText(
                        text = "%APPDATA%\\github-fork-sync\\tokens.dat",
                        style = type.mono(11.5f, palette.muted),
                    )
                    BasicText(
                        text = "GitHub API：https://api.github.com",
                        style = type.style(11.5f, palette.muted),
                    )
                }
            }
        }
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
    val border = when {
        editing -> palette.accent.copy(alpha = 0.6f)
        token.active -> palette.accent.copy(alpha = 0.55f)
        else -> palette.stroke
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .background(palette.layer, RoundedCornerShape(6.dp))
            .border(1.dp, border, RoundedCornerShape(6.dp))
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GfsDot(
            color = if (token.active) palette.success else palette.faint,
            size = 8f,
        )
        BasicText(
            text = token.name,
            style = type.style(12.5f, palette.ink),
            modifier = Modifier.width(160.dp),
        )
        BasicText(
            text = if (token.revealed) token.value.orEmpty() else token.masked,
            style = type.mono(11.5f, palette.muted),
            modifier = Modifier.weight(1f),
        )
        if (token.active) {
            Row(
                modifier = Modifier
                    .height(18.dp)
                    .background(palette.accent.copy(alpha = 0.14f), RoundedCornerShape(9.dp))
                    .padding(horizontal = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                BasicText(text = "当前", style = type.style(10.5f, palette.accent))
            }
        } else {
            GfsButton(text = "设为当前", tone = GfsTone.Ghost, onClick = onActivate)
        }
        GfsIconButton(
            icon = if (token.revealed) "eye-off" else "eye",
            tooltip = if (token.revealed) "隐藏 Token" else "显示 Token",
            onClick = onReveal,
        )
        GfsIconButton(icon = "pencil", tooltip = "编辑 Token", onClick = onEdit)
        GfsIconButton(icon = "trash", tooltip = "删除 Token", onClick = onDelete)
    }
}
