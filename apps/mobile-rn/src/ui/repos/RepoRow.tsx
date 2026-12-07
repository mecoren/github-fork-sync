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
            {visible(columns, 'status') ? (
              <View style={styles.metaItem}>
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
            ) : null}
            {visible(columns, 'updated') ? (
              <View style={styles.metaItem}>
                {visible(columns, 'status') ? (
                  <Text
                    allowFontScaling={false}
                    style={font(12, fontScale, { color: palette.faint })}>
                    ·
                  </Text>
                ) : null}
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
            ) : null}
            {visible(columns, 'homepage') && row.homepageLabel ? (
              <View style={styles.metaItem}>
                <Text
                  allowFontScaling={false}
                  style={font(12, fontScale, { color: palette.faint })}>
                  ·
                </Text>
                <Pressable
                  accessibilityRole="link"
                  accessibilityLabel={row.homepageLabel}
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
            ) : null}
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
