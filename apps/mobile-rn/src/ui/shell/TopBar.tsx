import { Pressable, StyleSheet, Text, View } from 'react-native';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { IconButton } from '../widgets/Button';
import { Icon } from '../widgets/Icon';

export function TopBar({ controller }: { controller: AppController }) {
  const { palette, fontScale, font } = useGfsTheme();
  const theme = useAppStore(state => state.meta?.theme ?? 'system');
  const activeToken = useAppStore(
    state => state.meta?.activeTokenName ?? null,
  );
  // 与 GPUI 的标题栏按钮一致：System 第一次点击选择 Dark，再点切 Light。
  const nextTheme = theme === 'dark' ? 'light' : 'dark';

  return (
    <View style={styles.bar}>
      <Icon name="git-fork" size={metrics.brandIcon} color={palette.accent} />
      <Text
        allowFontScaling={false}
        style={[
          font(14, fontScale, { color: palette.ink }),
          styles.brand,
        ]}>
        GitHub Fork 同步
      </Text>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel="选择 Token"
        onPress={() => controller.toggleTokenMenu()}
        style={styles.token}>
        <Text
          allowFontScaling={false}
          numberOfLines={1}
          style={[
            font(12, fontScale, { color: palette.muted }),
            styles.tokenText,
          ]}>
          {activeToken ?? '未选择 Token'}
        </Text>
        <Icon name="chevron-down" size={12} color={palette.faint} />
      </Pressable>
      <View style={styles.spacer} />
      <IconButton
        icon={theme === 'dark' ? 'sun' : 'moon'}
        label={theme === 'dark' ? '切换到亮色主题' : '切换到暗色主题'}
        tone="ghost"
        onPressed={() => controller.setTheme(nextTheme)}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  bar: {
    height: metrics.topBarHeight,
    flexDirection: 'row',
    alignItems: 'center',
    paddingLeft: 12,
    paddingRight: 4,
  },
  brand: {
    marginLeft: 10,
  },
  token: {
    flexDirection: 'row',
    alignItems: 'center',
    marginLeft: 8,
    flexShrink: 1,
    minHeight: 44,
  },
  tokenText: {
    flexShrink: 1,
  },
  spacer: {
    flex: 1,
  },
});
