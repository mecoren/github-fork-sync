package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.theme.GfsIcon
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.basic.TextField
import top.yukonga.miuix.kmp.theme.MiuixTheme

/** Miuix 原生输入框封装：保留原生填充面、圆角与聚焦描边。 */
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
    val field = rememberTextFieldState(value)
    SyncTextFieldState(field, value, onValueChange)
    val textStyle = if (mono) {
        MiuixTheme.textStyles.main.copy(fontFamily = FontFamily.Monospace)
    } else {
        MiuixTheme.textStyles.main
    }
    TextField(
        state = field,
        modifier = modifier.fillMaxWidth(),
        cornerRadius = 14.dp,
        label = label,
        useLabelAsPlaceholder = true,
        lineLimits = TextFieldLineLimits.SingleLine,
        textStyle = textStyle,
        keyboardOptions = if (masked) {
            KeyboardOptions(keyboardType = KeyboardType.Password)
        } else {
            KeyboardOptions.Default
        },
        outputTransformation = if (masked) TokenMaskOutputTransformation else null,
        trailingIcon = trailingIcon,
    )
}

/** 逐字符等长替换为圆点，保持光标与选区映射不变。 */
private object TokenMaskOutputTransformation : OutputTransformation {
    override fun TextFieldBuffer.transformOutput() {
        if (length > 0) {
            replace(0, length, "•".repeat(length))
        }
    }
}

/** 图标 + 说明文字，用于页面底部提示。 */
@Composable
fun GfsInlineHint(icon: String, text: String, modifier: Modifier = Modifier) {
    val colors = MiuixTheme.colorScheme
    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GfsIcon(icon, 14.dp, colors.onSurfaceVariantSummary)
        Spacer(Modifier.width(6.dp))
        Text(
            text = text,
            style = MiuixTheme.textStyles.footnote2,
            color = colors.onSurfaceVariantSummary,
        )
    }
}
