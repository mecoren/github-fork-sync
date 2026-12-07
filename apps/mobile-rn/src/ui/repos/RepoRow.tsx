import { memo, useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import type { ColumnDto, RowDto } from '../../bridge/dto';
import { haptic } from '../../platform/haptics';
import { openUrl } from '../../platform/effects';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Checkbox } from '../widgets/Checkbox';
import { Icon } from '../widgets/Icon';
import { StatusDot } from '../widgets/Surface';

function visible(columns: ColumnDto[], key: string): boolean {
  return columns.some(column => column.key === key && !column.hidden);
}

export interface RepoRowProps {
  row: RowDto;
  columns: ColumnDto[];
  /** Rust 端保存的完整列顺序（含 name），移动端按它排列次级信息。 */
  order: string[];
  selected: boolean;
  detailSelected: boolean;
  showDescription: boolean;
  extent: number;
  onTap: () => void;
  onLongPress: () => void;
  onCheck: (checked: boolean) => void;
}

function RepoRowInner({
  row,
  columns,
  order,
  selected,
  detailSelected,
  showDescription,
  extent,
  onTap,
  onLongPress,
  onCheck,
}: RepoRowProps) {
  const { palette, fontScale, font } = useGfsTheme();
  const [pressed, setPressed] = useState(false);
  const hasDescription =
    showDescription && (row.description ?? '').length > 0;
  // 名称与描述在移动端固定为标题/副标题；状态、更新、主页按 Rust 列序排列，
  // 让「字段与排序」里的上移/下移能直接在列表中看到效果。
  const metaKeys = (order.length > 0
    ? order
    : ['status', 'updated', 'homepage']
  ).filter(
    key =>
      (key === 'status' || key === 'updated' || key === 'homepage') &&
      visible(columns, key) &&
      (key !== 'homepage' || Boolean(row.homepageLabel)),
  );

  const backgroundColor = detailSelected
    ? palette.selectionTint
    : selected || pressed
      ? palette.hover
      : 'transparent';

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${row.name} ${row.owner}`}
      delayLongPress={350}
      onPress={onTap}
      onLongPress={() => {
        haptic('impactMedium');
        onLongPress();
      }}
      onPressIn={() => setPressed(true)}
      onPressOut={() => setPressed(false)}
      style={[styles.hit, { height: extent }]}>
      <View
        pointerEvents="none"
        style={[StyleSheet.absoluteFill, { backgroundColor }]}
      />
      {detailSelected ? (
        <View
          style={[
            styles.selectionBar,
            { backgroundColor: palette.accent },
          ]}
        />
      ) : null}
      <View style={styles.content}>
        <View style={styles.checkbox}>
          <Checkbox
            checked={selected}
            onChanged={row.fork ? onCheck : null}
          />
        </View>
        <View style={styles.body}>
          <View style={styles.nameRow}>
            <Icon
              name={row.fork ? 'git-fork' : 'book'}
              size={15}
              color={row.fork ? palette.accent : palette.faint}
            />
            <Text
              allowFontScaling={false}
              numberOfLines={1}
              style={[
                font(13, fontScale, { color: palette.ink }),
                styles.name,
              ]}>
              {row.name}
            </Text>
            <Text
              allowFontScaling={false}
              numberOfLines={1}
              style={[
                font(12, fontScale, { color: palette.muted }),
                styles.owner,
              ]}>
              {row.owner}
            </Text>
          </View>
          {hasDescription ? (
            <Text
              allowFontScaling={false}
              numberOfLines={1}
              style={[
                font(12, fontScale, { color: palette.muted }),
                styles.description,
              ]}>
              {row.description}
            </Text>
          ) : null}
          <View style={styles.metaRow}>
            {metaKeys.map((key, index) => {
              const separator =
                index > 0 ? (
                  <Text
                    allowFontScaling={false}
                    style={font(12, fontScale, { color: palette.faint })}>
                    ·
                  </Text>
                ) : null;
              if (key === 'status') {
                return (
                  <View key={key} style={styles.metaItem}>
                    {separator}
                    <StatusDot
                      color={palette.status(row.statusKind)}
                      size={7}
                    />
                    <Text
                      allowFontScaling={false}
                      numberOfLines={1}
                      style={[
                        font(12, fontScale, { color: palette.ink }),
                        styles.metaText,
                      ]}>
                      {row.statusText}
                    </Text>
                  </View>
                );
              }
              if (key === 'updated') {
                return (
                  <View key={key} style={styles.metaItem}>
                    {separator}
                    <Text
                      allowFontScaling={false}
                      numberOfLines={1}
                      style={[
                        font(12, fontScale, { color: palette.muted }),
                        styles.metaText,
                      ]}>
                      更新 {row.updated}
                    </Text>
                  </View>
                );
              }
              return (
                <View key={key} style={styles.metaItem}>
                  {separator}
                  <Pressable
                    accessibilityRole="link"
                    accessibilityLabel={row.homepageLabel ?? '主页'}
                    onPress={event => {
                      event.stopPropagation();
                      if (row.homepageUrl) {
                        void openUrl(row.homepageUrl);
                      }
                    }}>
                    <Text
                      allowFontScaling={false}
                      numberOfLines={1}
                      style={[
                        font(12, fontScale, { color: palette.accent }),
                        styles.homepage,
                      ]}>
                      {row.homepageLabel}
                    </Text>
                  </Pressable>
                </View>
              );
            })}
          </View>
        </View>
      </View>
    </Pressable>
  );
}

export const RepoRow = memo(RepoRowInner);

export function rowExtentFor(
  columns: ColumnDto[],
  rows: RowDto[],
): number {
  const descriptionVisible = visible(columns, 'description');
  const anyDescription = rows.some(
    row => (row.description ?? '').length > 0,
  );
  return descriptionVisible && anyDescription
    ? metrics.rowWithDescription
    : metrics.rowWithoutDescription;
}

const styles = StyleSheet.create({
  hit: {
    justifyContent: 'center',
    overflow: 'hidden',
  },
  selectionBar: {
    position: 'absolute',
    left: 0,
    top: 8,
    bottom: 8,
    width: 3,
    borderRadius: 2,
  },
  content: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    paddingHorizontal: metrics.rowPaddingX,
    paddingVertical: metrics.rowPaddingY,
  },
  checkbox: {
    marginTop: 1,
  },
  body: {
    flex: 1,
    marginLeft: 4,
  },
  nameRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  name: {
    marginLeft: 6,
    flexShrink: 1,
  },
  owner: {
    marginLeft: 6,
    flexShrink: 1,
  },
  description: {
    marginTop: 2,
  },
  metaRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginTop: 4,
  },
  metaItem: {
    flexDirection: 'row',
    alignItems: 'center',
    marginRight: 6,
    flexShrink: 1,
  },
  metaText: {
    marginLeft: 5,
    flexShrink: 1,
  },
  homepage: {
    marginLeft: 6,
    maxWidth: 160,
  },
});
