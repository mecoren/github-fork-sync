import { useCallback, useEffect, useState } from 'react';
import { BackHandler, StyleSheet, View } from 'react-native';
import type { RowDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { ActionSheet } from './ActionSheet';
import { ColumnsSheet } from './ColumnsSheet';
import { DetailPanel } from './DetailPanel';
import { DetailSheet } from './DetailSheet';
import { FilterBar } from './FilterBar';
import { MetricsBand } from './MetricsBand';
import { RepoList } from './RepoList';
import { SearchField } from './SearchField';

export function ReposPage({
  controller,
  expanded = false,
}: {
  controller: AppController;
  expanded?: boolean;
}) {
  const [columnsOpen, setColumnsOpen] = useState(false);
  const detail = useAppStore(state => state.detail);
  const detailsShown = useAppStore(state => state.meta?.detailsShown ?? false);
  const detailId = useAppStore(state => state.meta?.detailId ?? null);
  const menu = useAppStore(state => state.meta?.menu ?? null);
  const columns = useAppStore(state => state.columns);
  const layout = useAppStore(state => state.layout);
  const sortKey = useAppStore(state => state.meta?.sortKey ?? 'updated');
  const sortDescending = useAppStore(
    state => state.meta?.sortDescending ?? true,
  );

  // 抽屉可见性以 Rust 的 detailsShown/detailId 为唯一来源：菜单“查看详情”
  // 只改 Rust 状态，若再用本地 detailOpen 判定抽屉就会打不开或双份状态冲突。
  const visibleDetail =
    detailsShown && detail !== null && detailId !== null;
  // 宽屏把详情固定在右侧；手机/平板仍用底部抽屉。
  const sidePanelOpen = expanded && visibleDetail && detail !== null;

  const closeDetail = useCallback(() => {
    if (detailsShown) {
      controller.toggleDetails();
    }
  }, [controller, detailsShown]);

  const setLocalSheetOpen = useAppStore(state => state.setLocalSheetOpen);
  useEffect(() => {
    setLocalSheetOpen(visibleDetail || columnsOpen);
    return () => setLocalSheetOpen(false);
  }, [columnsOpen, setLocalSheetOpen, visibleDetail]);

  useEffect(() => {
    const subscription = BackHandler.addEventListener(
      'hardwareBackPress',
      () => {
        if (columnsOpen) {
          setColumnsOpen(false);
          return true;
        }
        if (visibleDetail) {
          closeDetail();
          return true;
        }
        return false;
      },
    );
    return () => subscription.remove();
  }, [closeDetail, columnsOpen, visibleDetail]);

  const openDetail = useCallback(
    (_index: number, row: RowDto) => {
      controller.selectDetail(row.id);
    },
    [controller],
  );

  return (
    <View
      style={styles.page}
      onLayout={event =>
        controller.syncViewport(event.nativeEvent.layout.width)
      }>
      <View style={styles.bodyRow}>
        <View style={styles.contentColumn}>
          <View style={styles.searchGap} />
          <SearchField controller={controller} />
          <View style={styles.searchGap} />
          <MetricsBand />
          <FilterBar
            controller={controller}
            onOpenColumns={() => setColumnsOpen(true)}
          />
          <View style={styles.listGap} />
          <RepoList
            controller={controller}
            onOpen={openDetail}
            onOpenColumns={() => setColumnsOpen(true)}
          />
        </View>
        {sidePanelOpen && detail ? (
          <DetailPanel
            detail={detail}
            controller={controller}
            onClose={closeDetail}
            width={metrics.detailPanelWidth}
          />
        ) : null}
      </View>
      {!sidePanelOpen ? (
        <DetailSheet
          visible={visibleDetail}
          detail={detail}
          controller={controller}
          onClose={closeDetail}
        />
      ) : null}
      <ActionSheet menu={menu} controller={controller} />
      <ColumnsSheet
        visible={columnsOpen}
        columns={columns}
        layout={layout}
        sortKey={sortKey}
        sortDescending={sortDescending}
        controller={controller}
        onClose={() => setColumnsOpen(false)}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  page: {
    flex: 1,
  },
  bodyRow: {
    flex: 1,
    flexDirection: 'row',
  },
  contentColumn: {
    flex: 1,
  },
  searchGap: {
    height: 4,
  },
  listGap: {
    height: 6,
  },
});
