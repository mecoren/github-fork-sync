import { Pressable, StyleSheet, Text, View } from 'react-native';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';

export function FilterChip({
  label,
  count,
  selected,
  onPress,
}: {
  label: string;
  count: number;
  selected: boolean;
  onPress: () => void;
}) {
  const { palette, fontScale, font, mono } = useGfsTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ selected }}
      accessibilityLabel={`${label} ${count}`}
      onPress={onPress}
      style={styles.hit}>
      <View
        style={[
          styles.chip,
          {
            backgroundColor: selected ? palette.controlChecked : palette.control,
            borderColor: selected ? palette.strokeStrong : palette.stroke,
          },
        ]}>
        <Text
          allowFontScaling={false}
          style={font(12, fontScale, {
            color: selected ? palette.ink : palette.muted,
            height: 1.2,
          })}>
          {label}
        </Text>
        <Text
          allowFontScaling={false}
          style={[
            mono(11, fontScale, selected ? palette.ink : palette.faint),
            styles.count,
          ]}>
          {count}
        </Text>
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  hit: {
    height: metrics.buttonHitHeight,
    justifyContent: 'center',
  },
  chip: {
    height: metrics.chopHeight,
    borderRadius: 4,
    borderWidth: 1,
    paddingHorizontal: metrics.chopPaddingX,
    flexDirection: 'row',
    alignItems: 'center',
    marginRight: 6,
  },
  count: {
    marginLeft: 5,
  },
});
