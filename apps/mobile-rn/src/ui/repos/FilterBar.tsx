import { ScrollView, StyleSheet, Text, View } from 'react-native';
import type { StatusFilter } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { FilterChip } from '../widgets/FilterChip';
import { IconButton } from '../widgets/Button';
import { Segmented } from '../widgets/Segmented';

const filters: Array<{ key: StatusFilter; label: string }> = [
  { key: 'all', label: '全部' },
  { key: 'behind', label: '落后' },
  { key: 'ahead', label: '领先' },
  { key: 'latest', label: '最新' },
  { key: 'problem', label: '异常' },
];

export function FilterBar({
  controller,
  onOpenColumns,
}: {
  controller: AppController;
  onOpenColumns: () => void;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const meta = useAppStore(state => state.meta);
  if (!meta) {
    return null;
  }
  const busy = meta.checking || meta.syncing;
  const selected = meta.selectedCount;
  const countOf = (key: StatusFilter): number => {
    switch (key) {
      case 'behind':
        return meta.counts.behind;
      case 'ahead':
        return meta.counts.ahead;
      case 'latest':
        return meta.counts.latest;
      case 'problem':
        return meta.counts.problem;
      default:
        return meta.counts.all;
    }
  };

  return (
    <View>
      <View style={styles.row}>
        <View style={styles.scope}>
          <Segmented
            segments={[
              { key: 'forks', label: 'Fork', icon: 'git-fork' },
              { key: 'all', label: '全部', icon: 'list' },
            ]}
            selected={meta.onlyForks ? 'forks' : 'all'}
            onSelected={key => controller.setOnlyForks(key === 'forks')}
          />
        </View>
        <View style={styles.spacer} />
        <IconButton
          icon="refresh-cw"
          label="检查状态"
          onPressed={busy ? null : () => controller.checkStatus()}
          busy={meta.checking}
        />
        <IconButton
          icon="git-fork"
          label={selected > 0 ? `同步选中 ${selected}` : '同步选中'}
          tone={selected > 0 ? 'accent' : 'plain'}
          onPressed={busy ? null : () => controller.requestSync()}
          busy={meta.syncing}
        />
        <IconButton
          icon="columns-3"
          label="字段与排序"
          onPressed={onOpenColumns}
        />
      </View>
      <ScrollView
        horizontal
        showsHorizontalScrollIndicator={false}
        contentContainerStyle={styles.chips}>
        {filters.map(filter => (
          <FilterChip
            key={filter.key}
            label={filter.label}
            count={countOf(filter.key)}
            selected={meta.filter === filter.key}
            onPress={() => controller.setFilter(filter.key)}
          />
        ))}
        <View style={styles.resultWrap}>
          <Text
            allowFontScaling={false}
            style={font(11, fontScale, { color: palette.faint })}>
            {meta.viewLen} 条结果
          </Text>
        </View>
      </ScrollView>
    </View>
  );
}

const styles = StyleSheet.create({
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: metrics.pagePadding,
  },
  scope: {
    width: 160,
  },
  spacer: {
    flex: 1,
  },
  chips: {
    paddingHorizontal: metrics.pagePadding,
    alignItems: 'center',
  },
  resultWrap: {
    justifyContent: 'center',
    paddingLeft: 4,
  },
});
