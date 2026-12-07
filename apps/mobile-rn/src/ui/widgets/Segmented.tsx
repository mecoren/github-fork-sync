import { useEffect, useRef, useState } from 'react';
import {
  Animated,
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import { metrics } from '../../theme/mobileMetrics';
import { easeMove, SEGMENT_DURATION } from '../../theme/motion';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from './Icon';

export interface Segment {
  key: string;
  label: string;
  icon?: string;
}

/**
 * GPUI 分段控件：轨道 p2/gap2/圆角 6，选项 26 高，胶囊 250ms ease_move。
 * 移动端把触控热区扩到 44，视觉尺寸不变。
 */
export function Segmented({
  segments,
  selected,
  onSelected,
  iconsOnly = false,
}: {
  segments: Segment[];
  selected: string;
  onSelected: (key: string) => void;
  iconsOnly?: boolean;
}) {
  const { palette, fontScale, reduceMotion, font } = useGfsTheme();
  const [width, setWidth] = useState(0);
  const index = Math.max(
    0,
    segments.findIndex(segment => segment.key === selected),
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
      duration: SEGMENT_DURATION,
      easing: easeMove,
      useNativeDriver: true,
    }).start();
  }, [index, position, reduceMotion]);

  const innerWidth = Math.max(0, width - 6);
  const itemWidth = segments.length > 0 ? innerWidth / segments.length : 0;

  return (
    <View style={styles.hit}>
      <View
        onLayout={event => setWidth(event.nativeEvent.layout.width)}
        style={[
          styles.track,
          {
            backgroundColor: palette.layer,
            borderColor: palette.stroke,
          },
        ]}>
        {itemWidth > 0 ? (
          <Animated.View
            pointerEvents="none"
            style={[
              styles.pill,
              {
                width: itemWidth,
                backgroundColor: palette.controlChecked,
                borderColor: palette.stroke,
                shadowColor: '#000',
                shadowOpacity: 0.08,
                shadowOffset: { width: 0, height: 1 },
                shadowRadius: 2,
                elevation: 1,
                transform: [
                  {
                    translateX: Animated.multiply(position, itemWidth),
                  },
                ],
              },
            ]}
          />
        ) : null}
        <View style={styles.row}>
          {segments.map(segment => {
            const active = segment.key === selected;
            return (
              <Pressable
                key={segment.key}
                accessibilityRole="button"
                accessibilityState={{ selected: active }}
                accessibilityLabel={segment.label}
                hitSlop={{ top: 8, bottom: 8 }}
                onPress={() => onSelected(segment.key)}
                style={styles.optionHit}>
                <View style={styles.option}>
                  {segment.icon ? (
                    <Icon
                      name={segment.icon}
                      size={14}
                      color={active ? palette.ink : palette.muted}
                    />
                  ) : null}
                  {!iconsOnly ? (
                    <Text
                      allowFontScaling={false}
                      numberOfLines={1}
                      style={[
                        font(13, fontScale, {
                          color: active ? palette.ink : palette.muted,
                          height: 1.2,
                        }),
                        segment.icon ? styles.labelGap : null,
                      ]}>
                      {segment.label}
                    </Text>
                  ) : null}
                </View>
              </Pressable>
            );
          })}
        </View>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  hit: {
    height: metrics.buttonHitHeight,
    justifyContent: 'center',
  },
  track: {
    height: metrics.segmentTrackHeight,
    borderRadius: metrics.segmentRadius,
    borderWidth: 1,
    padding: metrics.segmentPadding,
  },
  pill: {
    position: 'absolute',
    left: metrics.segmentPadding + 1,
    top: metrics.segmentPadding,
    height: metrics.segmentItemHeight,
    borderRadius: metrics.segmentItemRadius,
    borderWidth: 1,
  },
  row: {
    flexDirection: 'row',
    height: metrics.segmentItemHeight,
  },
  optionHit: {
    flex: 1,
    justifyContent: 'center',
  },
  option: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    paddingHorizontal: 4,
  },
  labelGap: {
    marginLeft: 6,
  },
});
