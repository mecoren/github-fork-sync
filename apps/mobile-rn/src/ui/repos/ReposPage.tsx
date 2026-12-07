import { useCallback, useEffect, useState } from 'react';
import { BackHandler, StyleSheet, View } from 'react-native';
import type { RowDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { ActionSheet } from './ActionSheet';
import { ColumnsSheet } from './ColumnsSheet';
import { DetailSheet } from './DetailSheet';
import { FilterBar } from './FilterBar';
import { MetricsBand } from './MetricsBand';
import { RepoList } from './RepoList';
import { SearchField } from './SearchField';

export function ReposPage({ controller }: { controller: AppController }) {
  const [detailOpen, setDetailOpen] = useState(false);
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

  const closeDetail = useCallback(() => {
    setDetailOpen(false);
    if (detailsShown) {
      controller.toggleDetails();
    }
  }, [controller, detailsShown]);

  const setLocalSheetOpen = useAppStore(state => state.setLocalSheetOpen);
  useEffect(() => {
    setLocalSheetOpen(detailOpen || columnsOpen);
    return () => setLocalSheetOpen(false);
  }, [columnsOpen, detailOpen, setLocalSheetOpen]);

  useEffect(() => {
    const subscription = BackHandler.addEventListener(
      'hardwareBackPress',
      () => {
        if (columnsOpen) {
          setColumnsOpen(false);
          return true;
        }
        if (detailOpen) {
          closeDetail();
          return true;
        }
        return false;
      },
    );
    return () => subscription.remove();
  }, [closeDetail, columnsOpen, detailOpen]);

  const openDetail = useCallback(
    (index: number, row: RowDto) => {
      const closing = detailsShown && detailId === row.id;
      controller.selectDetail(row.id);
      setDetailOpen(!closing);
    },
    [controller, detailId, detailsShown],
  );

  const visibleDetail =
    detailOpen && detailsShown && detail !== null && detailId !== null;

  return (
    <View
      style={styles.page}
      onLayout={event =>
        controller.syncViewport(event.nativeEvent.layout.width)
      }>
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
      <DetailSheet
        visible={visibleDetail}
        detail={detail}
        controller={controller}
        onClose={closeDetail}
      />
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
  searchGap: {
    height: 4,
  },
  listGap: {
    height: 6,
  },
});
