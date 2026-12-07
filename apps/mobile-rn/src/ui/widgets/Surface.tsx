import type { ReactNode } from 'react';
import { StyleSheet, Text, View, type StyleProp, type ViewStyle } from 'react-native';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Icon } from './Icon';
import { Spinner } from './Spinner';

export function Card({
  children,
  padding = 12,
  radius = metrics.smallCardRadius,
  style,
}: {
  children: ReactNode;
  padding?: number;
  radius?: number;
  style?: StyleProp<ViewStyle>;
}) {
  const { palette } = useGfsTheme();
  return (
    <View
      style={[
        styles.card,
        {
          backgroundColor: palette.surface,
          borderColor: palette.stroke,
          borderRadius: radius,
          padding,
        },
        style,
      ]}>
      {children}
    </View>
  );
}

export function StatusDot({
  color,
  size = 7,
}: {
  color: string;
  size?: number;
}) {
  return (
    <View
      style={{ width: size, height: size, borderRadius: size / 2, backgroundColor: color }}
    />
  );
}

export function InfoRow({
  label,
  value,
}: {
  label: string;
  value: string;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <View style={[styles.infoRow, { borderBottomColor: palette.stroke }]}>
      <Text
        allowFontScaling={false}
        style={[font(12, fontScale, { color: palette.muted }), { width: 76 }]}>
        {label}
      </Text>
      <Text
        allowFontScaling={false}
        style={[font(12.5, fontScale, { color: palette.ink }), styles.infoValue]}>
        {value}
      </Text>
    </View>
  );
}

export function Divider({ color }: { color: string }) {
  return <View style={{ height: 1, backgroundColor: color }} />;
}

export function SectionLabel({ children }: { children: ReactNode }) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <Text
      allowFontScaling={false}
      style={[font(11, fontScale, { color: palette.muted }), styles.section]}>
      {children}
    </Text>
  );
}

export function EmptyState({
  icon,
  title,
  body,
  action,
}: {
  icon: string;
  title: string;
  body: string;
  action?: ReactNode;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <View style={styles.empty}>
      <Icon name={icon} size={metrics.iconEmpty} color={palette.faint} />
      <Text
        allowFontScaling={false}
        style={[font(13.5, fontScale, { color: palette.ink }), styles.emptyTitle]}>
        {title}
      </Text>
      <Text
        allowFontScaling={false}
        style={[
          font(12.5, fontScale, { color: palette.muted, height: 1.4 }),
          styles.emptyBody,
        ]}>
        {body}
      </Text>
      {action ? <View style={styles.emptyAction}>{action}</View> : null}
    </View>
  );
}

export function LoadingState({
  title,
  body,
}: {
  title: string;
  body?: string;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <View style={styles.empty}>
      <Spinner size={40} />
      <Text
        allowFontScaling={false}
        style={[font(13.5, fontScale, { color: palette.ink }), styles.emptyTitle]}>
        {title}
      </Text>
      {body ? (
        <Text
          allowFontScaling={false}
          style={[
            font(12.5, fontScale, { color: palette.muted, height: 1.4 }),
            styles.emptyBody,
          ]}>
          {body}
        </Text>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  card: {
    borderWidth: 1,
  },
  infoRow: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    paddingVertical: 5,
    borderBottomWidth: StyleSheet.hairlineWidth,
  },
  infoValue: {
    flex: 1,
  },
  section: {
    paddingLeft: 4,
    paddingBottom: 6,
  },
  empty: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    padding: 24,
  },
  emptyTitle: {
    marginTop: 12,
    textAlign: 'center',
  },
  emptyBody: {
    marginTop: 4,
    textAlign: 'center',
    maxWidth: 360,
  },
  emptyAction: {
    marginTop: 16,
  },
});
