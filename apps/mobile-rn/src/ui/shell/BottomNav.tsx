import { useEffect, useRef, useState } from 'react';
import {
  Animated,
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import {
  NAV_INDICATOR_DURATION,
  easeOutCubic,
} from '../../theme/motion';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from '../widgets/Icon';

/** 移动端底部导航：GPUI 导航项 + 3×16 指示条，220ms 滑动。 */
export function BottomNav({ controller }: { controller: AppController }) {
  const { palette, fontScale, font, reduceMotion } = useGfsTheme();
  const pages = useAppStore(state => state.pages);
  const current = useAppStore(state => state.meta?.page ?? 'repos');
  const [width, setWidth] = useState(0);
  const index = Math.max(
    0,
    pages.findIndex(page => page.key === current),
  );
  const position = useRef(new Animated.Value(index)).current;
  const previous = useRef(index);

  useEffect(() => {
    if (previous.current === index) {
      return;
    }
    previous.current = index;
    if (reduceMotion) {
      position.setValue(index);
      return;
    }
    Animated.timing(position, {
      toValue: index,
      duration: NAV_INDICATOR_DURATION,
      easing: easeOutCubic,
      useNativeDriver: true,
    }).start();
  }, [index, position, reduceMotion]);

  if (pages.length === 0) {
    return null;
  }
  const itemWidth = width / pages.length;

  return (
    <View
      onLayout={event => setWidth(event.nativeEvent.layout.width)}
      style={[
        styles.bar,
        {
          backgroundColor: palette.surface,
          borderTopColor: palette.stroke,
        },
      ]}>
      {itemWidth > 0 ? (
        <Animated.View
          pointerEvents="none"
          style={[
            styles.indicator,
            {
              width: metrics.bottomNavIndicatorWidth,
              height: metrics.bottomNavIndicatorHeight,
              borderRadius: metrics.bottomNavIndicatorHeight / 2,
              backgroundColor: palette.accent,
              left: itemWidth / 2 - metrics.bottomNavIndicatorWidth / 2,
              transform: [
                { translateX: Animated.multiply(position, itemWidth) },
              ],
            },
          ]}
        />
      ) : null}
      <View style={styles.row}>
        {pages.map(page => {
          const selected = page.key === current;
          return (
            <Pressable
              key={page.key}
              accessibilityRole="tab"
              accessibilityState={{ selected }}
              accessibilityLabel={page.label}
              onPress={() => controller.setPage(page.key)}
              style={styles.item}>
              <Icon
                name={page.icon}
                size={metrics.bottomNavIcon}
                color={selected ? palette.accent : palette.faint}
              />
              <Text
                allowFontScaling={false}
                style={[
                  font(11, fontScale, {
                    color: selected ? palette.ink : palette.muted,
                    height: 1.2,
                  }),
                  styles.label,
                ]}>
                {page.label}
              </Text>
            </Pressable>
          );
        })}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  bar: {
    height: metrics.bottomNavHeight,
    borderTopWidth: 1,
  },
  indicator: {
    position: 'absolute',
    top: 0,
  },
  row: {
    flex: 1,
    flexDirection: 'row',
  },
  item: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  label: {
    marginTop: 4,
  },
});
