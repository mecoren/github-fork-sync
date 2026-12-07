import { Pressable, StyleSheet, View } from 'react-native';
import { metrics } from '../../theme/mobileMetrics';
import { haptic } from '../../platform/haptics';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from './Icon';

export function Checkbox({
  checked,
  indeterminate = false,
  onChanged,
}: {
  checked: boolean;
  indeterminate?: boolean;
  onChanged?: ((next: boolean) => void) | null;
}) {
  const { palette } = useGfsTheme();
  const active = checked || indeterminate;
  const enabled = Boolean(onChanged);

  const face = (
    <View
      style={[
        styles.face,
        {
          backgroundColor: active ? palette.accent : palette.background,
          borderColor: active ? palette.accent : palette.strokeStrong,
        },
      ]}>
      {checked ? (
        <Icon name="check" size={metrics.iconSmall} color={palette.onAccent} />
      ) : indeterminate ? (
        <View
          style={[styles.indeterminate, { backgroundColor: palette.onAccent }]}
        />
      ) : null}
    </View>
  );

  if (!enabled) {
    return <View style={[styles.hit, styles.disabled]}>{face}</View>;
  }

  return (
    <Pressable
      accessibilityRole="checkbox"
      accessibilityState={{ checked: indeterminate ? 'mixed' : checked }}
      hitSlop={2}
      onPress={() => {
        haptic('selection');
        onChanged?.(!checked);
      }}
      style={({ pressed }) => [styles.hit, pressed ? styles.pressed : null]}>
      {face}
    </Pressable>
  );
}

const styles = StyleSheet.create({
  hit: {
    width: metrics.checkboxHit,
    height: metrics.checkboxHit,
    alignItems: 'center',
    justifyContent: 'center',
  },
  face: {
    width: metrics.checkboxSize,
    height: metrics.checkboxSize,
    borderRadius: metrics.checkboxRadius,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  indeterminate: {
    width: 8,
    height: 1.5,
  },
  pressed: {
    opacity: 0.65,
  },
  disabled: {
    opacity: 0.45,
  },
});
