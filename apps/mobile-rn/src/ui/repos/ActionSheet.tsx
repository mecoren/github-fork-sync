import { useEffect, useState } from 'react';
import {
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import type { MenuDto, MenuItemDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { IconButton } from '../widgets/Button';
import { Icon } from '../widgets/Icon';
import { BottomSheet } from '../widgets/Sheet';

function MenuTile({
  item,
  onPress,
}: {
  item: MenuItemDto;
  onPress: () => void;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  if (item.separator) {
    return (
      <View style={styles.separatorWrap}>
        <View
          style={[styles.separator, { backgroundColor: palette.stroke }]}
        />
      </View>
    );
  }
  const color = item.disabled ? palette.faint : palette.ink;
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled: item.disabled, selected: item.checked }}
      disabled={item.disabled}
      onPress={onPress}
      style={({ pressed }) => [
        styles.item,
        pressed && !item.disabled
          ? { backgroundColor: palette.hover }
          : null,
      ]}>
      <View style={styles.iconCell}>
        {item.icon ? (
          <Icon name={item.icon} size={16} color={color} />
        ) : null}
      </View>
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[font(13, fontScale, { color }), styles.label]}>
        {item.label}
      </Text>
      {item.checked ? (
        <Icon name="check" size={14} color={palette.accent} />
      ) : null}
      {item.hasChildren ? (
        <Icon name="chevron-right" size={14} color={palette.faint} />
      ) : null}
    </Pressable>
  );
}

/** 长按行/表头菜单的移动端形态：底部操作面板，完整渲染 Rust 菜单。 */
export function ActionSheet({
  menu,
  controller,
}: {
  menu: MenuDto | null;
  controller: AppController;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const [lastMenu, setLastMenu] = useState<MenuDto | null>(menu);
  useEffect(() => {
    if (menu) {
      setLastMenu(menu);
    }
  }, [menu]);
  if (!lastMenu) {
    return null;
  }
  const sub = lastMenu.openSub !== null;
  const items = sub ? lastMenu.subItems : lastMenu.items;
  const heading = sub ? '复制' : lastMenu.heading;

  return (
    <BottomSheet
      visible={menu !== null}
      onClose={() => controller.closeTableMenu()}
      maxHeightFactor={0.8}
      background="flyout">
      <View style={styles.heading}>
        <Text
          allowFontScaling={false}
          numberOfLines={1}
          style={[
            font(14, fontScale, { color: palette.ink }),
            styles.headingText,
          ]}>
          {heading}
        </Text>
        <IconButton
          icon="window-close"
          label="关闭"
          tone="ghost"
          onPressed={() => controller.closeTableMenu()}
        />
      </View>
      {sub ? (
        <Pressable
          accessibilityRole="button"
          onPress={() => controller.menuBack()}
          style={styles.back}>
          <View style={styles.backChevron}>
            <Icon name="chevron-right" size={14} color={palette.muted} />
          </View>
          <Text
            allowFontScaling={false}
            style={[
              font(12, fontScale, { color: palette.muted }),
              styles.backText,
            ]}>
            返回
          </Text>
        </Pressable>
      ) : null}
      <ScrollView
        style={styles.list}
        contentContainerStyle={styles.listContent}
        showsVerticalScrollIndicator={false}>
        {items.map((item, index) => (
          <MenuTile
            key={`${item.label}-${index}`}
            item={item}
            onPress={() => controller.menuClick(index, sub)}
          />
        ))}
      </ScrollView>
    </BottomSheet>
  );
}

const styles = StyleSheet.create({
  heading: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingLeft: 16,
    paddingRight: 4,
    paddingBottom: 2,
  },
  headingText: {
    flex: 1,
  },
  back: {
    height: 40,
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: 16,
  },
  backText: {
    marginLeft: 6,
  },
  backChevron: {
    transform: [{ rotate: '180deg' }],
  },
  list: {
    flexShrink: 1,
  },
  listContent: {
    paddingHorizontal: 8,
    paddingBottom: 8,
  },
  item: {
    height: metrics.menuRowHeight,
    borderRadius: 4,
    paddingHorizontal: 10,
    flexDirection: 'row',
    alignItems: 'center',
  },
  iconCell: {
    width: 22,
  },
  label: {
    flex: 1,
  },
  separatorWrap: {
    paddingVertical: 4,
    paddingHorizontal: 4,
  },
  separator: {
    height: 1,
  },
});
