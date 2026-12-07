import {
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import type {
  ColumnDto,
  LayoutDto,
  SortKey,
} from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useGfsTheme } from '../ThemeProvider';
import { Button, IconButton } from '../widgets/Button';
import { Checkbox } from '../widgets/Checkbox';
import { Icon } from '../widgets/Icon';
import { BottomSheet } from '../widgets/Sheet';
import { SectionLabel } from '../widgets/Surface';

function MiniButton({
  icon,
  label,
  active = false,
  enabled = true,
  onTap,
}: {
  icon: string;
  label: string;
  active?: boolean;
  enabled?: boolean;
  onTap: () => void;
}) {
  const { palette } = useGfsTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ disabled: !enabled, selected: active }}
      disabled={!enabled}
      onPress={onTap}
      style={[
        styles.mini,
        active ? { backgroundColor: palette.selectionTint } : null,
        !enabled ? styles.miniDisabled : null,
      ]}>
      <Icon
        name={icon}
        size={14}
        color={active ? palette.accent : palette.muted}
      />
    </Pressable>
  );
}

function FieldRow({
  column,
  fieldKey,
  sortKey,
  descending,
  hidden,
  canHide,
  canMoveUp,
  canMoveDown,
  onSort,
  onToggleColumn,
  onMove,
  fullIndex,
}: {
  column: ColumnDto | undefined;
  fieldKey: string;
  sortKey: SortKey;
  descending: boolean;
  hidden: boolean;
  canHide: boolean;
  canMoveUp: boolean;
  canMoveDown: boolean;
  onSort: (key: SortKey, descending: boolean) => void;
  onToggleColumn: (key: string) => void;
  onMove: (from: number, to: number) => void;
  fullIndex: number;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const label = column?.label ?? fieldKey;
  const active = sortKey === fieldKey;
  return (
    <View
      style={[styles.fieldRow, { borderBottomColor: palette.stroke }]}>
      <Checkbox
        checked={!hidden}
        onChanged={canHide ? () => onToggleColumn(fieldKey) : null}
      />
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[
          font(12.5, fontScale, {
            color: hidden ? palette.faint : palette.ink,
          }),
          styles.fieldLabel,
        ]}>
        {label}
      </Text>
      <MiniButton
        icon="arrow-up"
        label="升序"
        active={active && !descending}
        onTap={() => onSort(fieldKey as SortKey, false)}
      />
      <MiniButton
        icon="arrow-down"
        label="降序"
        active={active && descending}
        onTap={() => onSort(fieldKey as SortKey, true)}
      />
      <MiniButton
        icon="chevron-up"
        label="上移"
        enabled={canMoveUp}
        onTap={() => onMove(fullIndex, fullIndex - 1)}
      />
      <MiniButton
        icon="chevron-down"
        label="下移"
        enabled={canMoveDown}
        onTap={() => onMove(fullIndex, fullIndex + 1)}
      />
    </View>
  );
}

export function ColumnsSheet({
  visible,
  columns,
  layout,
  sortKey,
  sortDescending,
  controller,
  onClose,
}: {
  visible: boolean;
  columns: ColumnDto[];
  layout: LayoutDto | null;
  sortKey: SortKey;
  sortDescending: boolean;
  controller: AppController;
  onClose: () => void;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  if (!layout) {
    return null;
  }
  const order =
    layout.order.length > 0
      ? layout.order
      : columns.map(column => column.key);
  const byKey = new Map(columns.map(column => [column.key, column]));
  // move_column 的索引以完整列（含固定选择列与名称列）为准：select=0、name=1，
  // 第一个可移动列是 2；隐藏列不参与 Rust 的可见列表，因此也不能在这里移动。
  const movableKeys = order.filter(
    key => key !== 'name' && !layout.hidden.includes(key),
  );
  const fullIndexFor = (key: string): number | null => {
    if (key === 'name' || layout.hidden.includes(key)) {
      return null;
    }
    const index = movableKeys.indexOf(key);
    return index < 0 ? null : index + 2;
  };

  return (
    <BottomSheet
      visible={visible}
      onClose={onClose}
      maxHeightFactor={0.86}
      background="flyout">
      <View style={styles.heading}>
        <Text
          allowFontScaling={false}
          style={[
            font(14, fontScale, { color: palette.ink }),
            styles.headingText,
          ]}>
          字段与排序
        </Text>
        <IconButton
          icon="window-close"
          label="关闭"
          tone="ghost"
          onPressed={onClose}
        />
      </View>
      <ScrollView
        style={styles.list}
        contentContainerStyle={styles.body}
        showsVerticalScrollIndicator={false}>
        <SectionLabel>按字段排序</SectionLabel>
        {order.map(fieldKey => {
          const fullIndex = fullIndexFor(fieldKey);
          return (
            <FieldRow
              key={fieldKey}
              fieldKey={fieldKey}
              column={byKey.get(fieldKey)}
              sortKey={sortKey}
              descending={sortDescending}
              hidden={layout.hidden.includes(fieldKey)}
              canHide={fieldKey !== 'name'}
              canMoveUp={fullIndex !== null && fullIndex > 2}
              canMoveDown={
                fullIndex !== null && fullIndex < movableKeys.length + 1
              }
              onSort={(key, descending) => controller.setSort(key, descending)}
              onToggleColumn={key => controller.toggleRepoColumn(key)}
              onMove={(from, to) => controller.moveColumn(from, to)}
              fullIndex={fullIndex ?? 0}
            />
          );
        })}
        <View style={styles.sectionGap} />
        <SectionLabel>布局</SectionLabel>
        <View style={styles.switchRow}>
          <Checkbox
            checked={layout.autoWidth}
            onChanged={value => controller.setRepoAutoWidth(value)}
          />
          <Text
            allowFontScaling={false}
            style={[
              font(12.5, fontScale, { color: palette.ink }),
              styles.switchLabel,
            ]}>
            自动宽度
          </Text>
        </View>
        <View style={styles.switchRow}>
          <Checkbox
            checked={layout.fullWidth}
            onChanged={
              layout.autoWidth
                ? () => controller.toggleRepoFullWidth()
                : null
            }
          />
          <Text
            allowFontScaling={false}
            style={[
              font(12.5, fontScale, {
                color: layout.autoWidth ? palette.ink : palette.faint,
              }),
              styles.switchLabel,
            ]}>
            全宽
          </Text>
        </View>
        <Text
          allowFontScaling={false}
          style={[
            font(11, fontScale, { color: palette.faint, height: 1.4 }),
            styles.hint,
          ]}>
          移动端以整行信息块展示字段；列宽动作映射为自动宽度与全宽。
        </Text>
        <View style={styles.reset}>
          <Button
            label="恢复默认列"
            icon="rotate-ccw"
            onPressed={() => controller.resetRepoColumns()}
          />
        </View>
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
  list: {
    flexShrink: 1,
  },
  body: {
    paddingHorizontal: 16,
    paddingBottom: 16,
  },
  fieldRow: {
    height: 48,
    flexDirection: 'row',
    alignItems: 'center',
    borderBottomWidth: StyleSheet.hairlineWidth,
  },
  fieldLabel: {
    flex: 1,
    marginLeft: 2,
  },
  mini: {
    width: 34,
    height: 40,
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: 4,
  },
  miniDisabled: {
    opacity: 0.3,
  },
  sectionGap: {
    height: 8,
  },
  switchRow: {
    height: 48,
    flexDirection: 'row',
    alignItems: 'center',
  },
  switchLabel: {
    marginLeft: 10,
  },
  hint: {
    marginTop: 4,
    paddingHorizontal: 4,
  },
  reset: {
    marginTop: 12,
    flexDirection: 'row',
  },
});
