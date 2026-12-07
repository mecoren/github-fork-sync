import { useEffect, useRef } from 'react';
import { Animated, Easing, View } from 'react-native';
import { SPINNER_DURATION } from '../../theme/motion';
import { withAlpha } from '../../theme/palette';
import { useGfsTheme } from '../ThemeProvider';

/**
 * GPUI loading_spinner：1200ms 线性，轨道 28% 透明，点位于 42% 半径处。
 * reduce motion 时停在 12 点。使用 View + Animated，避免额外原生依赖。
 */
export function Spinner({
  size = 16,
  color,
}: {
  size?: number;
  color?: string;
}) {
  const { palette, reduceMotion } = useGfsTheme();
  const progress = useRef(new Animated.Value(0)).current;

  useEffect(() => {
    if (reduceMotion) {
      progress.stopAnimation();
      progress.setValue(0);
      return;
    }
    const loop = Animated.loop(
      Animated.timing(progress, {
        toValue: 1,
        duration: SPINNER_DURATION,
        easing: Easing.linear,
        useNativeDriver: true,
      }),
    );
    loop.start();
    return () => loop.stop();
  }, [progress, reduceMotion]);

  const stroke = Math.max(1, Math.round(size * 0.08));
  const radius = (size - stroke) / 2;
  const center = size / 2;
  const orbit = (radius - stroke / 2) * 0.42;
  const dotRadius = Math.max(1, radius * 0.34);
  const ink = color ?? palette.accent;
  const rotation = progress.interpolate({
    inputRange: [0, 1],
    outputRange: ['0deg', '360deg'],
  });

  return (
    <View style={{ width: size, height: size }}>
      <View
        style={{
          position: 'absolute',
          left: stroke / 2,
          top: stroke / 2,
          width: Math.max(0, size - stroke),
          height: Math.max(0, size - stroke),
          borderRadius: Math.max(0, size - stroke) / 2,
          borderWidth: stroke,
          borderColor: withAlpha(ink, 0.28),
        }}
      />
      <Animated.View
        style={{
          width: size,
          height: size,
          transform: [{ rotate: rotation }],
        }}>
        <View
          style={{
            position: 'absolute',
            left: center - dotRadius,
            top: center - orbit - dotRadius,
            width: dotRadius * 2,
            height: dotRadius * 2,
            borderRadius: dotRadius,
            backgroundColor: ink,
          }}
        />
      </Animated.View>
    </View>
  );
}
