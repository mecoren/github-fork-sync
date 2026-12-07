import { StyleSheet, Text, View } from 'react-native';
import { useShallow } from 'zustand/react/shallow';
import { useAppStore } from '../../state/store';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { StatusDot } from '../widgets/Surface';

function Metric({
  label,
  value,
  hint,
  dotColor,
  dividedLeft = false,
}: {
  label: string;
  value: number;
  hint: string;
  dotColor: string;
  dividedLeft?: boolean;
}) {
  const { palette, fontScale, font, display } = useGfsTheme();
  return (
    <View
      style={[
        styles.cell,
        dividedLeft
          ? { borderLeftWidth: 1, borderLeftColor: palette.stroke }
          : null,
      ]}>
      <View style={styles.labelRow}>
        <StatusDot color={dotColor} size={6} />
        <Text
          allowFontScaling={false}
          numberOfLines={1}
          style={[
            font(12, fontScale, { color: palette.muted }),
            styles.label,
          ]}>
          {label}
        </Text>
      </View>
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[display(22, fontScale, palette.ink), styles.value]}>
        {value}
      </Text>
      <Text
        allowFontScaling={false}
        numberOfLines={1}
        style={[
          font(12, fontScale, { color: palette.muted, height: 1.2 }),
          styles.hint,
        ]}>
        {hint}
      </Text>
    </View>
  );
}

/** 指标带：GPUI 4 列；移动端 2×2，单格 72 高。 */
export function MetricsBand() {
  const { palette } = useGfsTheme();
  const data = useAppStore(
    useShallow(state => ({
      repos: state.meta?.repoCount ?? 0,
      forks: state.meta?.forkCount ?? 0,
      behind: state.meta?.counts.behind ?? 0,
      selected: state.meta?.selectedCount ?? 0,
    })),
  );
  return (
    <View
      style={[
        styles.band,
        {
          backgroundColor: palette.surface,
          borderColor: palette.stroke,
        },
      ]}>
      <View style={styles.row}>
        <Metric
          label="仓库总数"
          value={data.repos}
          hint="已加载到本地的仓库"
          dotColor={palette.ink}
        />
        <Metric
          label="Fork 数"
          value={data.forks}
          hint="可检查与同步的 Fork"
          dotColor={palette.accent}
          dividedLeft
        />
      </View>
      <View style={[styles.divider, { backgroundColor: palette.stroke }]} />
      <View style={styles.row}>
        <Metric
          label="落后上游"
          value={data.behind}
          hint="默认分支落后于上游"
          dotColor={palette.warning}
        />
        <Metric
          label="已选 Fork"
          value={data.selected}
          hint="将参与批量同步"
          dotColor={palette.accent}
          dividedLeft
        />
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  band: {
    marginHorizontal: metrics.pagePadding,
    marginVertical: metrics.metricsMargin,
    borderWidth: 1,
    borderRadius: metrics.metricsRadius,
    overflow: 'hidden',
  },
  row: {
    flexDirection: 'row',
  },
  cell: {
    flex: 1,
    height: metrics.metricsCellHeight,
    paddingHorizontal: metrics.metricsPaddingX,
    justifyContent: 'center',
  },
  labelRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  label: {
    marginLeft: 6,
  },
  value: {
    marginTop: 2,
  },
  hint: {
    marginTop: 1,
  },
  divider: {
    height: 1,
  },
});
