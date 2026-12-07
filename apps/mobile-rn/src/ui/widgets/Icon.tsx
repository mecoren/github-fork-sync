import { useMemo } from 'react';
import { Animated, type StyleProp, type ViewStyle } from 'react-native';
import type { IconMotion } from '../../theme/motion';
import { motionOutput } from '../../theme/motion';
import { iconComponent, iconKey } from '../icons';

export interface IconProps {
  name: string;
  size?: number;
  color: string;
  style?: StyleProp<ViewStyle>;
}

/** 静态 Lucide 图标；name 支持 Rust 下发的 `xxx.svg`。 */
export function Icon({ name, size = 16, color, style }: IconProps) {
  const Component = iconComponent(name);
  if (!Component) {
    return null;
  }
  return (
    <Component
      width={size}
      height={size}
      color={color}
      style={style as never}
    />
  );
}

export interface AnimatedIconProps extends IconProps {
  progress: Animated.Value;
  motion: IconMotion;
}

/** 按压时播放 GPUI 同款图标姿态（Spin/Swing/Nudge/Pop/Blink）。 */
export function AnimatedIcon({
  name,
  size = 16,
  color,
  progress,
  motion,
  style,
}: AnimatedIconProps) {
  const outputs = useMemo(() => motionOutput(motion), [motion]);
  const inputRange = useMemo(
    () => outputs.rotate.map((_, index) => index / (outputs.rotate.length - 1)),
    [outputs.rotate],
  );
  const animatedStyle = useMemo(
    () => ({
      transform: [
        {
          translateX: progress.interpolate({
            inputRange,
            outputRange: outputs.translateX,
          }),
        },
        {
          translateY: progress.interpolate({
            inputRange,
            outputRange: outputs.translateY,
          }),
        },
        {
          rotate: progress.interpolate({
            inputRange,
            outputRange: outputs.rotate,
          }),
        },
        {
          scaleX: progress.interpolate({
            inputRange,
            outputRange: outputs.scaleX,
          }),
        },
        {
          scaleY: progress.interpolate({
            inputRange,
            outputRange: outputs.scaleY,
          }),
        },
      ],
    }),
    [inputRange, outputs, progress],
  );
  return (
    <Animated.View style={[animatedStyle, style]}>
      <Icon name={name} size={size} color={color} />
    </Animated.View>
  );
}

export { iconKey };
