import { useRef, useState } from 'react';
import {
  Animated,
  Easing,
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import { iconMotion } from '../../theme/motion';
import { metrics } from '../../theme/mobileMetrics';
import { withAlpha } from '../../theme/palette';
import { useGfsTheme } from '../ThemeProvider';
import { AnimatedIcon } from './Icon';
import { Spinner } from './Spinner';

export type ButtonTone = 'plain' | 'accent' | 'danger' | 'ghost';

export interface ButtonProps {
  label: string;
  icon?: string;
  tone?: ButtonTone;
  onPressed?: (() => void) | null;
  busy?: boolean;
  iconOnly?: boolean;
  expand?: boolean;
  accessibilityLabel?: string;
}

/** GPUI `.btn`：32 高、1px 描边、4 圆角；移动端外包 44dp 热区。 */
export function Button({
  label,
  icon,
  tone = 'plain',
  onPressed,
  busy = false,
  iconOnly = false,
  expand = false,
  accessibilityLabel,
}: ButtonProps) {
  const { palette, fontScale, reduceMotion, font } = useGfsTheme();
  const [pressed, setPressed] = useState(false);
  const progress = useRef(new Animated.Value(1)).current;
  const enabled = Boolean(onPressed);
  const motion = icon ? iconMotion(icon) : null;

  const background =
    tone === 'plain'
      ? palette.control
      : tone === 'accent'
        ? palette.accent
        : tone === 'danger'
          ? palette.danger
          : 'transparent';
  const foreground =
    tone === 'accent'
      ? palette.onAccent
      : tone === 'danger'
        ? palette.onDanger
        : palette.ink;
  const border =
    tone === 'plain' ? palette.stroke : 'transparent';
  const pressedBackground =
    tone === 'plain' || tone === 'ghost'
      ? palette.press
      : withAlpha(tone === 'accent' ? palette.accent : palette.danger, 0.9);
  const pressedForeground =
    tone === 'plain' || tone === 'ghost' ? palette.muted : foreground;

  const playMotion = () => {
    if (!motion || reduceMotion) {
      return;
    }
    progress.setValue(0);
    Animated.timing(progress, {
      toValue: 1,
      duration: motion.duration,
      easing: Easing.linear,
      useNativeDriver: true,
    }).start();
  };

  const content = (
    <View
      style={[
        styles.visual,
        {
          height: metrics.buttonHeight,
          borderRadius: metrics.buttonRadius,
          borderColor: border,
          backgroundColor: pressed ? pressedBackground : background,
          paddingHorizontal: iconOnly ? 0 : 12,
          width: iconOnly ? metrics.buttonHeight : undefined,
        },
      ]}>
      {tone === 'plain' ? (
        <View
          pointerEvents="none"
          style={[
            styles.bottomEdge,
            { backgroundColor: palette.controlEdge },
          ]}
        />
      ) : null}
      <View style={styles.centerRow}>
        {busy ? (
          <Spinner
            size={14}
            color={pressed ? pressedForeground : foreground}
          />
        ) : icon && motion ? (
          <AnimatedIcon
            name={icon}
            size={metrics.iconButton}
            color={pressed ? pressedForeground : foreground}
            progress={progress}
            motion={motion}
          />
        ) : null}
        {!iconOnly && label ? (
          <Text
            allowFontScaling={false}
            numberOfLines={1}
            style={[
              font(13, fontScale, {
                color: pressed ? pressedForeground : foreground,
                height: 1.2,
              }),
              icon || busy ? styles.labelGap : null,
            ]}>
            {label}
          </Text>
        ) : null}
      </View>
    </View>
  );

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel ?? label}
      accessibilityState={{ disabled: !enabled, busy }}
      disabled={!enabled}
      onPressIn={() => {
        setPressed(true);
        playMotion();
      }}
      onPressOut={() => setPressed(false)}
      onPress={onPressed ?? undefined}
      style={({ pressed: isPressed }) => [
        styles.hit,
        {
          width: iconOnly ? metrics.buttonHitWidth : undefined,
          height: metrics.buttonHitHeight,
          alignSelf: expand ? 'stretch' : 'flex-start',
          flex: expand ? 1 : undefined,
          opacity: enabled ? 1 : 0.5,
        },
        expand && styles.expand,
        isPressed && !enabled ? styles.disabledPressed : null,
      ]}>
      <View
        style={[
          styles.hitCenter,
          expand ? styles.expand : null,
          iconOnly ? styles.iconCenter : null,
        ]}>
        {content}
      </View>
    </Pressable>
  );
}

export function IconButton({
  icon,
  label,
  tone = 'plain',
  onPressed,
  busy,
}: {
  icon: string;
  label: string;
  tone?: ButtonTone;
  onPressed?: (() => void) | null;
  busy?: boolean;
}) {
  return (
    <Button
      label={label}
      icon={icon}
      tone={tone}
      onPressed={onPressed}
      busy={busy}
      iconOnly
      accessibilityLabel={label}
    />
  );
}

export function ToolButton({
  icon,
  label,
  onPressed,
  busy,
}: {
  icon: string;
  label: string;
  onPressed?: (() => void) | null;
  busy?: boolean;
}) {
  return (
    <IconButton
      icon={icon}
      label={label}
      tone="ghost"
      onPressed={onPressed}
      busy={busy}
    />
  );
}

const styles = StyleSheet.create({
  hit: {
    flexDirection: 'row',
    justifyContent: 'center',
  },
  hitCenter: {
    flexDirection: 'row',
    justifyContent: 'center',
  },
  expand: {
    flex: 1,
    alignSelf: 'stretch',
  },
  iconCenter: {
    alignItems: 'center',
    justifyContent: 'center',
  },
  visual: {
    borderWidth: 1,
    justifyContent: 'center',
    overflow: 'visible',
  },
  bottomEdge: {
    position: 'absolute',
    left: 3,
    right: 3,
    bottom: -1,
    height: 1,
  },
  centerRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
  },
  labelGap: {
    marginLeft: 6,
  },
  disabledPressed: {
    opacity: 0.5,
  },
});
