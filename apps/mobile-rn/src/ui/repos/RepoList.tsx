import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  RefreshControl,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import {
  FlashList,
  type FlashListRef,
  type ListRenderItem,
} from '@shopify/flash-list';
import type { RowDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Button, IconButton } from '../widgets/Button';
import { Checkbox } from '../widgets/Checkbox';
import { EmptyState, LoadingState } from '../widgets/Surface';
import { RepoRow, rowExtentFor } from './RepoRow';

const sortLabels: Record<string, string> = {
  name: '名称',
  status: '状态',
  updated: '最新提交',
  description: '描述',
  homepage: '主页',
};

export function RepoList({
  controller,
  onOpen,
  onOpenColumns,
}: {
  controller: AppController;
  onOpen: (index: number, row: RowDto) => void;
  onOpenColumns: () => void;
}) {
  const { palette, fontScale, font, display } = useGfsTheme();
  const rows = useAppStore(state => state.rows);
  const columns = useAppStore(state => state.columns);
  const layout = useAppStore(state => state.layout);
  const order = useMemo(() => layout?.order ?? [], [layout]);
  const selectedSet = useAppStore(state => state.selectedSet);
  const selectionVersion = useAppStore(state => state.selectionVersion);
  const detailId = useAppStore(state => state.meta?.detailId ?? null);
  const detailsShown = useAppStore(
    state => state.meta?.detailsShown ?? false,
  );
  const viewLen = useAppStore(state => state.meta?.viewLen ?? 0);
  const allVisibleSelected = useAppStore(
    state => state.meta?.allVisibleSelected ?? false,
  );
  const visibleSelected = useAppStore(
    state => state.meta?.visibleSelected ?? 0,
  );
  const loading = useAppStore(state => state.meta?.loading ?? false);
  const fixture = useAppStore(state => state.meta?.fixture ?? false);
  const activeToken = useAppStore(state => state.meta?.activeTokenName ?? null);
  const sortKey = useAppStore(state => state.meta?.sortKey ?? 'updated');
  const sortDescending = useAppStore(
    state => state.meta?.sortDescending ?? true,
  );
  const scrollRequest = useAppStore(state => state.scrollRequest);
  const [refreshing, setRefreshing] = useState(false);
  const listRef = useRef<FlashListRef<RowDto>>(null);

  useEffect(() => {
    if (scrollRequest) {
      listRef.current?.scrollToIndex({
        index: scrollRequest.index,
        animated: true,
        viewPosition: 0,
      });
    }
  }, [scrollRequest]);

  const extent = rowExtentFor(columns, rows);
  const selectAll = () => controller.selectAllVisible(!allVisibleSelected);

  const renderItem: ListRenderItem<RowDto> = useCallback(
    ({ item, index }) => (
      <RepoRow
        row={item}
        columns={columns}
        order={order}
        selected={selectedSet.has(item.id)}
        detailSelected={detailsShown && detailId === item.id}
        showDescription={columns.some(
          column => column.key === 'description' && !column.hidden,
        )}
        extent={extent}
        onTap={() => onOpen(index ?? 0, item)}
        onLongPress={() =>
          controller.openRepoRowMenu(index ?? 0, null, 0, 0)
        }
        onCheck={checked => controller.setSyncSelected(item.id, checked)}
      />
    ),
    [columns, controller, detailId, detailsShown, extent, onOpen, order, selectedSet],
  );

  if (loading) {
    return (
      <LoadingState
        title="正在加载仓库…"
        body="正在从 api.github.com 读取仓库列表与默认分支最新提交。"
      />
    );
  }

  if (activeToken === null && !fixture) {
    return (
      <EmptyState
        icon="key-round"
        title="还没有可用的 Token"
        body="先添加一个 GitHub Personal Access Token，再加载仓库。"
        action={
          <Button
            label="添加 Token"
            icon="key-round"
            tone="accent"
            onPressed={() => controller.setPage('tokens')}
          />
        }
      />
    );
  }

  if (rows.length === 0) {
    return (
      <EmptyState
        icon="inbox"
        title="暂无仓库"
        body="选择一个 Token 后加载仓库，或调整搜索与筛选条件。"
        action={
          <Button
            label="重新加载仓库"
            icon="refresh-cw"
            onPressed={() => controller.loadRepos()}
          />
        }
      />
    );
  }

  const someSelected = !allVisibleSelected && visibleSelected > 0;

  return (
    <View style={styles.wrap}>
      <View style={styles.header}>
        <Checkbox
          checked={allVisibleSelected}
          indeterminate={someSelected}
          onChanged={selectAll}
        />
        <Text
          allowFontScaling={false}
          style={[display(15, fontScale, palette.ink), styles.count]}>
          {viewLen} 个仓库
        </Text>
        <View style={styles.spacer} />
        <Text
          allowFontScaling={false}
          style={[font(12, fontScale, { color: palette.muted })]}>
          按{sortLabels[sortKey] ?? sortKey}
          {sortDescending ? '降序' : '升序'}
        </Text>
        <IconButton
          icon={sortDescending ? 'arrow-down' : 'arrow-up'}
          label="字段与排序"
          tone="ghost"
          onPressed={onOpenColumns}
        />
      </View>
      <View style={{ height: 1, backgroundColor: palette.stroke }} />
      <FlashList
        ref={listRef}
        data={rows}
        renderItem={renderItem}
        keyExtractor={item => String(item.id)}
        extraData={{
          selectedSet,
          selectionVersion,
          detailId,
          columns,
          order,
          extent,
        }}
        getItemType={() => 'repo'}
        showsVerticalScrollIndicator={false}
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={() => {
              setRefreshing(true);
              controller.loadRepos();
              setTimeout(() => setRefreshing(false), 600);
            }}
            colors={[palette.accent]}
            tintColor={palette.accent}
            progressBackgroundColor={palette.surface}
          />
        }
        contentContainerStyle={styles.content}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  wrap: {
    flex: 1,
  },
  header: {
    height: metrics.listHeaderHeight,
    flexDirection: 'row',
    alignItems: 'center',
    paddingLeft: 2,
    paddingRight: 4,
  },
  count: {
    marginLeft: 4,
  },
  spacer: {
    flex: 1,
  },
  content: {
    paddingBottom: 8,
  },
});
