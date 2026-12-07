import { useEffect, useRef, useState, type ComponentRef } from 'react';
import {
  Pressable,
  StyleSheet,
  TextInput,
  View,
} from 'react-native';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { withAlpha } from '../../theme/palette';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from '../widgets/Icon';

/** GPUI 标题栏搜索框的移动端形态：36 高、4 圆角、聚焦/有内容时 accent 底线。 */
export function SearchField({ controller }: { controller: AppController }) {
  const { palette, fontScale, font } = useGfsTheme();
  const query = useAppStore(state => state.meta?.query ?? '');
  const focusTrigger = useAppStore(state => state.focusSearch);
  const [focused, setFocused] = useState(false);
  const [text, setText] = useState(query);
  const input = useRef<ComponentRef<typeof TextInput>>(null);
  const lastTrigger = useRef(focusTrigger);

  useEffect(() => {
    if (focusTrigger !== lastTrigger.current) {
      lastTrigger.current = focusTrigger;
      input.current?.focus();
    }
  }, [focusTrigger]);

  useEffect(() => {
    if (!focused && query !== text) {
      setText(query);
    }
  }, [focused, query, text]);

  const filled = text.trim().length > 0;
  const borderColor = filled
    ? withAlpha(palette.accent, 0.55)
    : palette.stroke;
  const background = filled ? palette.control : palette.layerStrong;

  return (
    <View style={styles.wrap}>
      <View
        style={[
          styles.face,
          {
            borderColor,
            backgroundColor: background,
          },
        ]}>
        {filled ? (
          <View
            pointerEvents="none"
            style={[
              StyleSheet.absoluteFill,
              { backgroundColor: withAlpha(palette.accent, 0.09) },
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
        <Icon name="search" size={14} color={palette.faint} />
        <TextInput
          ref={input}
          allowFontScaling={false}
          value={text}
          onChangeText={value => {
            setText(value);
            controller.queryChanged(value);
          }}
          onFocus={() => setFocused(true)}
          onBlur={() => setFocused(false)}
          placeholder="搜索仓库名称或描述"
          placeholderTextColor={palette.faint}
          autoCapitalize="none"
          autoCorrect={false}
          returnKeyType="search"
          cursorColor={palette.accent}
          selectionColor={palette.selectionTint}
          style={[
            font(13, fontScale, { color: palette.ink, height: 1.25 }),
            styles.input,
          ]}
        />
        {filled ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel="清除搜索"
            onPress={() => {
              setText('');
              controller.clearSearch();
            }}
            style={styles.clear}>
            <Icon name="window-close" size={13} color={palette.muted} />
          </Pressable>
        ) : null}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  wrap: {
    paddingHorizontal: metrics.pagePadding,
  },
  face: {
    height: metrics.searchHeight,
    borderRadius: metrics.searchRadius,
    borderWidth: 1,
    paddingLeft: 10,
    paddingRight: 4,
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
    marginLeft: 8,
    paddingVertical: 0,
    textAlignVertical: 'center',
  },
  clear: {
    width: 32,
    height: 32,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
