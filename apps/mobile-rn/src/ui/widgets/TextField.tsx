import { useState, type ReactNode } from 'react';
import { StyleSheet, TextInput, View } from 'react-native';
import { metrics } from '../../theme/mobileMetrics';
import { withAlpha } from '../../theme/palette';
import { useGfsTheme } from '../ThemeProvider';

export interface TextFieldProps {
  value: string;
  onChangeText: (value: string) => void;
  placeholder: string;
  secureTextEntry?: boolean;
  suffix?: ReactNode;
  onFocusChange?: (focused: boolean) => void;
  onSubmitEditing?: () => void;
  autoCapitalize?: 'none' | 'sentences' | 'words' | 'characters';
  keyboardType?: 'default' | 'numeric';
}

/** GPUI input_face 的移动端形态：32 视觉高、4 圆角、1px 描边、2px accent 聚焦底线。 */
export function TextField({
  value,
  onChangeText,
  placeholder,
  secureTextEntry = false,
  suffix,
  onFocusChange,
  onSubmitEditing,
  autoCapitalize = 'none',
  keyboardType = 'default',
}: TextFieldProps) {
  const { palette, fontScale, font } = useGfsTheme();
  const [focused, setFocused] = useState(false);
  const filled = value.trim().length > 0;
  const borderColor = filled
    ? withAlpha(palette.accent, 0.55)
    : focused
      ? palette.strokeStrong
      : palette.stroke;

  return (
    <View style={styles.hit}>
      <View
        style={[
          styles.face,
          {
            borderColor,
            backgroundColor: palette.layerStrong,
          },
        ]}>
        {filled ? (
          <View
            pointerEvents="none"
            style={[
              StyleSheet.absoluteFill,
              {
                backgroundColor: withAlpha(palette.accent, 0.09),
                borderRadius: metrics.inputHeight / 2 - 2,
              },
            ]}
          />
        ) : null}
        <View
          style={[
            styles.edge,
            {
              height: focused || filled ? 2 : 1,
              backgroundColor:
                focused || filled ? palette.accent : palette.controlEdge,
            },
          ]}
        />
        <TextInput
          allowFontScaling={false}
          value={value}
          onChangeText={onChangeText}
          placeholder={placeholder}
          placeholderTextColor={palette.faint}
          secureTextEntry={secureTextEntry}
          autoCapitalize={autoCapitalize}
          autoCorrect={false}
          keyboardType={keyboardType}
          onSubmitEditing={onSubmitEditing}
          cursorColor={palette.accent}
          selectionColor={palette.selectionTint}
          onFocus={() => {
            setFocused(true);
            onFocusChange?.(true);
          }}
          onBlur={() => {
            setFocused(false);
            onFocusChange?.(false);
          }}
          style={[
            font(13, fontScale, { color: palette.ink, height: 1.25 }),
            styles.input,
          ]}
        />
        {suffix ? <View style={styles.suffix}>{suffix}</View> : null}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  hit: {
    height: metrics.inputHitHeight,
    justifyContent: 'center',
  },
  face: {
    height: metrics.inputHeight,
    borderRadius: 4,
    borderWidth: 1,
    flexDirection: 'row',
    alignItems: 'center',
    overflow: 'visible',
  },
  edge: {
    position: 'absolute',
    left: 3,
    right: 3,
    bottom: -1,
  },
  input: {
    flex: 1,
    paddingHorizontal: 10,
    paddingVertical: 0,
    textAlignVertical: 'center',
  },
  suffix: {
    width: 32,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
