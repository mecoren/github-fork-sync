package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import ai.githubforksync.mobile.theme.LocalGfsTheme
import ai.githubforksync.mobile.theme.LocalGfsType
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.material.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.basic.TextFieldDefaults

/** Miuix 原生输入框封装：保持 Miuix 的填充面、圆角与聚焦描边。 */
@Composable
fun GfsMiuixTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    mono: Boolean = false,
    masked: Boolean = false,
    trailingIcon: (@Composable () -> Unit)? = null,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    var field by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    LaunchedEffect(value) {
        if (field.text != value) {
            field = TextFieldValue(value, TextRange(value.length))
        }
    }
    TextField(
        value = field,
        onValueChange = {
            field = it
            onValueChange(it.text)
        },
        modifier = modifier.fillMaxWidth(),
        colors = TextFieldDefaults.textFieldColors(
            backgroundColor = palette.cardHigh,
            labelColor = palette.muted,
            borderColor = palette.accent,
        ),
        cornerRadius = 14.dp,
        label = label,
        useLabelAsPlaceholder = true,
        singleLine = true,
        textStyle = if (mono) type.mono(14.5f, palette.ink) else type.style(15f, palette.ink),
        visualTransformation = if (masked) PasswordVisualTransformation() else VisualTransformation.None,
        trailingIcon = trailingIcon,
    )
}

/** 图标 + 说明文字，用于页面底部提示。 */
@Composable
fun GfsInlineHint(icon: String, text: String, modifier: Modifier = Modifier) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GfsIcon(icon, 14.dp, palette.muted)
        Spacer(Modifier.width(6.dp))
        Text(text = text, style = type.style(12f, palette.muted))
    }
}
