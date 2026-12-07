import {
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { useGfsTheme } from '../ThemeProvider';
import { Button, IconButton } from '../widgets/Button';
import { Icon } from '../widgets/Icon';
import { BottomSheet } from '../widgets/Sheet';
import { StatusDot } from '../widgets/Surface';

/** 顶栏 Token 选择：移动端用底部面板呈现 GPUI 的 token flyout。 */
export function TokenMenuSheet({ controller }: { controller: AppController }) {
  const { palette, fontScale, font } = useGfsTheme();
  const open = useAppStore(state => state.meta?.tokenMenuOpen ?? false);
  const tokens = useAppStore(state => state.tokens);

  return (
    <BottomSheet
      visible={open}
      onClose={() => controller.closeTokenMenu()}
      maxHeightFactor={0.6}
      background="flyout">
      <View style={styles.heading}>
        <Text
          allowFontScaling={false}
          style={[
            font(14, fontScale, { color: palette.ink }),
            styles.headingText,
          ]}>
          选择 Token
        </Text>
        <IconButton
          icon="window-close"
          label="关闭"
          tone="ghost"
          onPressed={() => controller.closeTokenMenu()}
        />
      </View>
      <View style={styles.list}>
        {tokens.length === 0 ? (
          <Text
            allowFontScaling={false}
            style={[
              font(12, fontScale, { color: palette.muted }),
              styles.empty,
            ]}>
            还没有保存任何 Token
          </Text>
        ) : (
          tokens.map(token => (
            <Pressable
              key={token.id}
              accessibilityRole="button"
              accessibilityState={{ selected: token.active }}
              onPress={() => controller.activateToken(token.id)}
              style={({ pressed }) => [
                styles.row,
                pressed ? { backgroundColor: palette.hover } : null,
              ]}>
              <StatusDot
                color={token.active ? palette.success : palette.faint}
                size={8}
              />
              <Text
                allowFontScaling={false}
                numberOfLines={1}
                style={[
                  font(13, fontScale, { color: palette.ink }),
                  styles.name,
                ]}>
                {token.name}
              </Text>
              {token.active ? (
                <Icon name="check" size={14} color={palette.accent} />
              ) : null}
            </Pressable>
          ))
        )}
        <View style={styles.manage}>
          <Button
            label="管理令牌"
            icon="key-round"
            onPressed={() => {
              controller.closeTokenMenu();
              controller.setPage('tokens');
            }}
          />
        </View>
      </View>
    </BottomSheet>
  );
}

const styles = StyleSheet.create({
  heading: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingLeft: 16,
    paddingRight: 4,
    paddingBottom: 2,
  },
  headingText: {
    flex: 1,
  },
  list: {
    paddingHorizontal: 8,
    paddingBottom: 8,
  },
  empty: {
    padding: 12,
  },
  row: {
    height: 48,
    borderRadius: 4,
    paddingHorizontal: 10,
    flexDirection: 'row',
    alignItems: 'center',
  },
  name: {
    flex: 1,
    marginLeft: 8,
  },
  manage: {
    marginTop: 4,
    paddingHorizontal: 4,
    paddingVertical: 4,
    flexDirection: 'row',
  },
});
