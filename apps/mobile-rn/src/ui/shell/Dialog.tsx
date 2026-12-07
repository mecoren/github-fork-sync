import { Modal, StyleSheet, Text, View } from 'react-native';
import type { DialogDto } from '../../bridge/dto';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Button } from '../widgets/Button';
import { Icon } from '../widgets/Icon';

/** 同步/删除确认：440 宽上限、p20、圆角 8、固定 28% 遮罩、无开合动画。 */
export function Dialog({
  dialog,
  onCancel,
  onConfirm,
}: {
  dialog: DialogDto;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const danger = dialog.kind === 'delete_token';
  const title = danger ? '删除 Token' : '同步选中的 Fork';
  const body = danger
    ? `确定删除「${dialog.tokenName ?? ''}」？此操作无法撤销。`
    : `确定同步 ${dialog.count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。`;
  const confirmLabel = danger ? '删除' : '开始同步';

  return (
    <Modal
      transparent
      visible
      animationType="none"
      statusBarTranslucent
      navigationBarTranslucent
      onRequestClose={onCancel}>
      <View style={styles.modalRoot}>
        <View
          pointerEvents="none"
          style={[
            StyleSheet.absoluteFill,
            { backgroundColor: palette.overlayScrim },
          ]}
        />
        <View style={styles.center}>
        <View
          accessibilityViewIsModal
          style={[
            styles.card,
            {
              maxWidth: metrics.dialogMaxWidth,
              backgroundColor: palette.flyout,
              borderColor: palette.stroke,
              padding: metrics.dialogPadding,
            },
          ]}>
          <View style={styles.titleRow}>
            <Icon
              name={danger ? 'triangle-alert' : 'git-fork'}
              size={20}
              color={danger ? palette.danger : palette.accent}
            />
            <Text
              allowFontScaling={false}
              style={[
                font(15, fontScale, { color: palette.ink }),
                styles.title,
              ]}>
              {title}
            </Text>
          </View>
          <Text
            allowFontScaling={false}
            style={[
              font(12.5, fontScale, {
                color: palette.muted,
                height: 1.6,
              }),
              styles.body,
            ]}>
            {body}
          </Text>
          <View style={styles.actions}>
            <Button label="取消" tone="plain" onPressed={onCancel} />
            <View style={styles.actionGap} />
            <Button
              label={confirmLabel}
              tone={danger ? 'danger' : 'accent'}
              onPressed={onConfirm}
            />
          </View>
          </View>
        </View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  modalRoot: {
    flex: 1,
  },
  center: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    padding: 16,
  },
  card: {
    width: '100%',
    borderRadius: 8,
    borderWidth: 1,
  },
  titleRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  title: {
    marginLeft: 8,
    flex: 1,
  },
  body: {
    marginTop: 14,
  },
  actions: {
    marginTop: 18,
    flexDirection: 'row',
    justifyContent: 'flex-end',
  },
  actionGap: {
    width: 8,
  },
});
