import { Pressable, StyleSheet, Text, View } from 'react-native';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from '../widgets/Icon';

/** 平板/宽屏左侧导航：76px 图标栏或 184px 带文字导航。 */
export function NavRail({
  controller,
  expanded,
}: {
  controller: AppController;
  expanded: boolean;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const pages = useAppStore(state => state.pages);
  const current = useAppStore(state => state.meta?.page ?? 'repos');
  const tokenName = useAppStore(
    state => state.meta?.activeTokenName ?? '未选择 Token',
  );
  const width = expanded ? metrics.navExpandedWidth : metrics.navRailWidth;
  const index = Math.max(
    0,
    pages.findIndex(page => page.key === current),
  );

  return (
    <View
      style={[
        styles.rail,
        {
          width,
          backgroundColor: palette.surface,
          borderRightColor: palette.stroke,
        },
      ]}>
      <View style={styles.items}>
        {index >= 0 ? (
          <View
            pointerEvents="none"
            style={[
              styles.indicator,
              {
                top: 8 + index * (metrics.navItemHeight + 4) + 10,
                backgroundColor: palette.accent,
              },
            ]}
          />
        ) : null}
        {pages.map(page => {
          const selected = page.key === current;
          return (
            <Pressable
              key={page.key}
              accessibilityRole="tab"
              accessibilityState={{ selected }}
              accessibilityLabel={page.label}
              onPress={() => controller.setPage(page.key)}
              style={[
                styles.item,
                expanded ? styles.itemExpanded : styles.itemRail,
                selected ? { backgroundColor: palette.hoverStrong } : null,
              ]}>
              <Icon
                name={page.icon}
                size={20}
                color={selected ? palette.ink : palette.muted}
              />
              {expanded ? (
                <Text
                  allowFontScaling={false}
                  numberOfLines={1}
                  style={[
                    font(13, fontScale, {
                      color: selected ? palette.ink : palette.muted,
                    }),
                    styles.itemLabel,
                  ]}>
                  {page.label}
                </Text>
              ) : null}
            </Pressable>
          );
        })}
      </View>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel="选择 Token"
        onPress={() => controller.toggleTokenMenu()}
        style={[
          styles.token,
          expanded ? styles.itemExpanded : styles.itemRail,
        ]}>
        <View
          style={{
            width: 7,
            height: 7,
            borderRadius: 3.5,
            backgroundColor: palette.success,
          }}
        />
        {expanded ? (
          <Text
            allowFontScaling={false}
            numberOfLines={1}
            style={[
              font(12.5, fontScale, { color: palette.muted }),
              styles.tokenLabel,
            ]}>
            {tokenName ?? '未选择 Token'}
          </Text>
        ) : null}
      </Pressable>
    </View>
  );
}

const styles = StyleSheet.create({
  rail: {
    borderRightWidth: 1,
    paddingVertical: 8,
    paddingHorizontal: 4,
  },
  items: {
    flex: 1,
  },
  indicator: {
    position: 'absolute',
    left: 0,
    width: 3,
    height: 16,
    borderRadius: 2,
  },
  item: {
    height: metrics.navItemHeight,
    borderRadius: 4,
    alignItems: 'center',
    justifyContent: 'center',
  },
  itemRail: {
    flexDirection: 'column',
  },
  itemExpanded: {
    flexDirection: 'row',
    justifyContent: 'flex-start',
    paddingHorizontal: 12,
  },
  itemLabel: {
    marginLeft: 12,
  },
  token: {
    height: 56,
    borderRadius: 4,
    alignItems: 'center',
    justifyContent: 'center',
  },
  tokenLabel: {
    flex: 1,
    marginLeft: 8,
  },
});
