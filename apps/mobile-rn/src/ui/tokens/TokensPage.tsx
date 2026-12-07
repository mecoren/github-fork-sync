import { useState } from 'react';
import {
  KeyboardAvoidingView,
  Platform,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import type { TokenDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { haptic } from '../../platform/haptics';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Button, IconButton } from '../widgets/Button';
import { Icon } from '../widgets/Icon';
import { Card, StatusDot } from '../widgets/Surface';
import { TextField } from '../widgets/TextField';

function TokenCard({
  token,
  editing,
  controller,
  onEdit,
}: {
  token: TokenDto;
  editing: boolean;
  controller: AppController;
  onEdit: () => void;
}) {
  const { palette, fontScale, font, mono } = useGfsTheme();
  return (
    <View
      style={[
        styles.tokenCard,
        {
          backgroundColor: token.active
            ? palette.selectionTint
            : palette.surface,
          borderColor: token.active
            ? palette.activeTokenBorder
            : palette.stroke,
        },
      ]}>
      <StatusDot
        color={token.active ? palette.success : palette.faint}
        size={8}
      />
      <View style={styles.tokenInfo}>
        <View style={styles.tokenTitleRow}>
          <Text
            allowFontScaling={false}
            numberOfLines={1}
            style={[
              font(13, fontScale, { color: palette.ink }),
              styles.tokenName,
            ]}>
            {token.name}
          </Text>
          {token.active ? (
            <View
              style={[
                styles.currentBadge,
                { backgroundColor: palette.selectionTint },
              ]}>
              <Text
                allowFontScaling={false}
                style={font(10, fontScale, {
                  color: palette.accent,
                  height: 1.1,
                })}>
                当前
              </Text>
            </View>
          ) : null}
          {editing ? (
            <Text
              allowFontScaling={false}
              style={[
                font(10, fontScale, { color: palette.muted }),
                styles.editing,
              ]}>
              编辑中
            </Text>
          ) : null}
        </View>
        <Text
          allowFontScaling={false}
          numberOfLines={1}
          style={[
            mono(11.5, fontScale, palette.muted),
            styles.tokenValue,
          ]}>
          {token.revealed ? (token.value ?? token.masked) : token.masked}
        </Text>
      </View>
      <IconButton
        icon="check"
        label={token.active ? '已是当前 Token' : '设为当前'}
        tone={token.active ? 'accent' : 'ghost'}
        onPressed={token.active ? null : () => controller.activateToken(token.id)}
      />
      <IconButton
        icon={token.revealed ? 'eye-off' : 'eye'}
        label={token.revealed ? '隐藏明文' : '显示明文'}
        tone="ghost"
        onPressed={() => controller.toggleRevealToken(token.id)}
      />
      <IconButton
        icon="pencil"
        label="编辑"
        tone="ghost"
        onPressed={() => {
          haptic('selection');
          onEdit();
        }}
      />
      <IconButton
        icon="trash"
        label="删除"
        tone="ghost"
        onPressed={() => controller.openDeleteToken(token.id)}
      />
    </View>
  );
}

export function TokensPage({ controller }: { controller: AppController }) {
  const { palette, fontScale, font } = useGfsTheme();
  const tokens = useAppStore(state => state.tokens);
  const editingToken = useAppStore(state => state.meta?.editingToken ?? null);
  const [name, setName] = useState('');
  const [value, setValue] = useState('');
  const [reveal, setReveal] = useState(false);

  const applyEdit = (nextName: string, nextValue: string) => {
    setName(nextName);
    setValue(nextValue);
    setReveal(true);
  };

  const beginEdit = (id: string) => {
    const edit = controller.editToken(id);
    if (edit) {
      applyEdit(edit.name, edit.value);
    }
  };

  const resetForm = () => {
    setName('');
    setValue('');
    setReveal(false);
  };

  const canSave = name.trim().length > 0 && value.trim().length > 0;

  return (
    <KeyboardAvoidingView
      style={styles.page}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}>
      <ScrollView
        style={styles.page}
        contentContainerStyle={styles.content}
        keyboardShouldPersistTaps="handled">
        <Card
          padding={14}
          radius={metrics.smallCardRadius}
          style={
            editingToken
              ? { borderColor: palette.editingBorder }
              : { borderColor: palette.stroke }
          }>
          <View style={styles.formTitle}>
            <Icon name="key-round" size={18} color={palette.accent} />
            <Text
              allowFontScaling={false}
              style={[
                font(14, fontScale, { color: palette.ink }),
                styles.formTitleText,
              ]}>
              {editingToken ? '编辑 Token' : '添加 Token'}
            </Text>
          </View>
          <View style={styles.fieldGap} />
          <TextField
            value={name}
            onChangeText={setName}
            placeholder="名称，例如 work"
          />
          <View style={styles.fieldGapSmall} />
          <TextField
            value={value}
            onChangeText={setValue}
            placeholder="ghp_…"
            secureTextEntry={!reveal}
            suffix={
              <IconButton
                icon={reveal ? 'eye-off' : 'eye'}
                label={reveal ? '隐藏 Token' : '显示 Token'}
                tone="ghost"
                onPressed={() => setReveal(current => !current)}
              />
            }
          />
          <View style={styles.fieldGap} />
          <View style={styles.formActions}>
            <Button
              label={editingToken ? '保存修改' : '保存 Token'}
              icon="check"
              tone="accent"
              onPressed={
                canSave
                  ? () => {
                      if (controller.saveToken(name, value)) {
                        resetForm();
                      }
                    }
                  : null
              }
            />
            {editingToken ? (
              <>
                <View style={styles.actionGap} />
                <Button
                  label="取消"
                  onPressed={() => {
                    controller.cancelEditToken();
                    resetForm();
                  }}
                />
              </>
            ) : null}
          </View>
        </Card>
        <View style={styles.listGap} />
        <Text
          allowFontScaling={false}
          style={[
            font(12, fontScale, { color: palette.muted }),
            styles.listLabel,
          ]}>
          已保存的 Token（{tokens.length}）
        </Text>
        {tokens.length === 0 ? (
          <Card padding={16} radius={metrics.smallCardRadius}>
            <Text
              allowFontScaling={false}
              style={font(12.5, fontScale, { color: palette.muted })}>
              还没有保存任何 Token。
            </Text>
          </Card>
        ) : (
          tokens.map(token => (
            <TokenCard
              key={token.id}
              token={token}
              editing={editingToken === token.id}
              controller={controller}
              onEdit={() => beginEdit(token.id)}
            />
          ))
        )}
        <Text
          allowFontScaling={false}
          style={[
            font(11, fontScale, { color: palette.faint, height: 1.5 }),
            styles.note,
          ]}>
          Token 通过 Android Keystore / iOS Keychain 保护的数据密钥加密，保存为应用私有目录下的 tokens.dat；明文不会写入磁盘。
        </Text>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  page: {
    flex: 1,
  },
  content: {
    padding: metrics.pagePadding,
    paddingBottom: 24,
  },
  formTitle: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  formTitleText: {
    marginLeft: 8,
  },
  fieldGap: {
    height: 10,
  },
  fieldGapSmall: {
    height: 4,
  },
  formActions: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  actionGap: {
    width: 8,
  },
  listGap: {
    height: 16,
  },
  listLabel: {
    paddingLeft: 4,
    paddingBottom: 6,
  },
  tokenCard: {
    borderRadius: metrics.smallCardRadius,
    borderWidth: 1,
    paddingLeft: 12,
    paddingRight: 2,
    paddingVertical: 6,
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: 8,
  },
  tokenInfo: {
    flex: 1,
    marginLeft: 8,
  },
  tokenTitleRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  tokenName: {
    flexShrink: 1,
  },
  currentBadge: {
    height: 17,
    borderRadius: 8.5,
    paddingHorizontal: 6,
    justifyContent: 'center',
    marginLeft: 6,
  },
  editing: {
    marginLeft: 6,
  },
  tokenValue: {
    marginTop: 2,
  },
  note: {
    marginTop: 12,
    paddingHorizontal: 4,
  },
});
