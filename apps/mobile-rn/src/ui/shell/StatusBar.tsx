import { StyleSheet, Text, View } from 'react-native';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Spinner } from '../widgets/Spinner';
import { StatusDot } from '../widgets/Surface';

export function StatusBar() {
  const { palette, fontScale, font } = useGfsTheme();
  const meta = useAppStore(state => state.meta);
  if (!meta) {
    return null;
  }
  const progress = meta.progress;
  const phaseLabel =
    progress?.phase === 'sync' ? '同步中' : progress ? '检查中' : '';
  const progressText = progress
    ? `${progress.phase === 'check' ? '检查' : '同步'} ${progress.done}/${progress.total} ${phaseLabel}`
    : '';
  const share =
    progress && progress.total > 0 ? progress.done / progress.total : 0;
  const selected = meta.selectedIds.length;

  return (
    <View style={styles.bar}>
      <StatusDot
        color={meta.activeTokenName === null ? palette.faint : palette.success}
        size={6}
      />
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[
          font(12, fontScale, { color: palette.faint }),
          styles.token,
        ]}>
        {meta.activeTokenName ?? '未选择 Token'}
      </Text>
      <Text
        allowFontScaling={false}
        style={[font(12, fontScale, { color: palette.faint }), styles.dot]}>
        ·
      </Text>
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[font(12, fontScale, { color: palette.faint }), styles.counts]}>
        {meta.repoCount} 个仓库 / {meta.forkCount} 个 Fork
      </Text>
      <View style={styles.spacer} />
      {progress ? (
        <>
          <Spinner size={12} />
          <Text
            allowFontScaling={false}
            numberOfLines={1}
            style={[
              font(12, fontScale, { color: palette.faint }),
              styles.progressText,
            ]}>
            {progressText}
          </Text>
          <View
            style={[
              styles.track,
              { backgroundColor: palette.stroke },
            ]}>
            <View
              style={[
                styles.fill,
                {
                  backgroundColor: palette.accent,
                  width: Math.max(0, Math.min(1, share)) * 120,
                },
              ]}
            />
          </View>
        </>
      ) : null}
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[font(12, fontScale, { color: palette.faint }), styles.selected]}>
        已选 {selected} · {meta.concurrency} 并发
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  bar: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: metrics.statusBarPaddingX,
    paddingTop: metrics.statusBarPaddingTop,
    paddingBottom: metrics.statusBarPaddingBottom,
  },
  token: {
    marginLeft: 6,
    flexShrink: 1,
  },
  dot: {
    marginHorizontal: 6,
  },
  counts: {
    flexShrink: 1,
  },
  spacer: {
    flex: 1,
    minWidth: 8,
  },
  progressText: {
    marginLeft: 6,
    marginRight: 8,
    maxWidth: 160,
  },
  track: {
    width: 120,
    height: 3,
    borderRadius: 1.5,
    overflow: 'hidden',
    marginRight: 12,
  },
  fill: {
    height: 3,
    borderRadius: 1.5,
  },
  selected: {
    flexShrink: 1,
  },
});
