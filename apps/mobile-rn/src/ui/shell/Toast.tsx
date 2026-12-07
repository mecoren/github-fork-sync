import { StyleSheet, Text, View } from 'react-native';
import type { ToastDto } from '../../bridge/dto';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from '../widgets/Icon';

export function Toast({ toast }: { toast: ToastDto }) {
  const { palette, fontScale, font } = useGfsTheme();
  const [icon, color] =
    toast.kind === 'success'
      ? (['circle-check', palette.success] as const)
      : toast.kind === 'error'
        ? (['circle-x', palette.danger] as const)
        : (['info', palette.accent] as const);
  return (
    <View pointerEvents="none" style={styles.wrap}>
      <View
        accessibilityLiveRegion="polite"
        style={[
          styles.toast,
          {
            backgroundColor: palette.tip,
            borderColor: palette.stroke,
            boxShadow: palette.shadowLg,
          },
        ]}>
        <Icon name={icon} size={16} color={color} />
        <Text
          allowFontScaling={false}
          style={[
            font(12, fontScale, { color: palette.ink, height: 1.45 }),
            styles.text,
          ]}>
          {toast.text}
        </Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  wrap: {
    position: 'absolute',
    left: 12,
    right: 12,
    bottom: 40,
    alignItems: 'center',
  },
  toast: {
    maxWidth: metrics.toastMaxWidth,
    width: '100%',
    flexDirection: 'row',
    alignItems: 'flex-start',
    padding: metrics.toastPadding,
    borderRadius: metrics.toastRadius,
    borderWidth: 1,
  },
  text: {
    flex: 1,
    marginLeft: 8,
  },
});
