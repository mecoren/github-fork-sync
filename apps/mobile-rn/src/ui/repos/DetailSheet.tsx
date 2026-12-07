import {
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import type { DetailDto } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { openUrl } from '../../platform/effects';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Button, IconButton } from '../widgets/Button';
import { Icon } from '../widgets/Icon';
import { BottomSheet } from '../widgets/Sheet';
import { Divider, StatusDot } from '../widgets/Surface';

function AddressRow({
  label,
  text,
  url,
}: {
  label: string;
  text: string;
  url: string | null;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <View style={styles.addressRow}>
      <Text
        allowFontScaling={false}
        style={[font(11.5, fontScale, { color: palette.muted }), { width: 56 }]}>
        {label}
      </Text>
      <Pressable
        disabled={url === null}
        accessibilityRole={url ? 'link' : 'text'}
        onPress={() => {
          if (url) {
            void openUrl(url);
          }
        }}
        style={styles.flex}>
        <Text
          allowFontScaling={false}
          numberOfLines={1}
          style={font(11.5, fontScale, {
            color: url ? palette.accent : palette.muted,
          })}>
          {text}
        </Text>
      </Pressable>
    </View>
  );
}

export function DetailSheet({
  visible,
  detail,
  controller,
  onClose,
}: {
  visible: boolean;
  detail: DetailDto | null;
  controller: AppController;
  onClose: () => void;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  const { height: screenHeight } = useWindowDimensions();
  const height = Math.min(540, screenHeight * 0.66);

  if (!detail) {
    return null;
  }
  const disabled = detail.busyCheck || detail.busySync;

  return (
    <BottomSheet
      visible={visible}
      onClose={onClose}
      height={height}
      radius={metrics.detailSheetRadius}
      background="surface"
      showHandle>
      <View style={styles.header}>
        <View style={styles.titleRow}>
          <Icon
            name={detail.fork ? 'git-fork' : 'book'}
            size={20}
            color={palette.accent}
          />
          <Text
            allowFontScaling={false}
            numberOfLines={1}
            style={[
              font(14, fontScale, { color: palette.ink }),
              styles.title,
            ]}>
            {detail.fullName}
          </Text>
          <View
            style={[
              styles.badge,
              { backgroundColor: palette.hoverStrong },
            ]}>
            <Text
              allowFontScaling={false}
              style={font(10.5, fontScale, {
                color: palette.muted,
                height: 1.1,
              })}>
              {detail.private ? 'Private' : 'Public'}
            </Text>
          </View>
          <IconButton
            icon="window-close"
            label="关闭详情"
            tone="ghost"
            onPressed={onClose}
          />
        </View>
        <Text
          allowFontScaling={false}
          numberOfLines={2}
          style={[
            font(12, fontScale, { color: palette.muted }),
            styles.description,
          ]}>
          {detail.description.length === 0 ? '暂无描述' : detail.description}
        </Text>
        <View style={styles.addresses}>
          <AddressRow
            label="上游仓库"
            text={detail.upstreamName ?? '—'}
            url={detail.upstreamUrl}
          />
          <AddressRow
            label="本项目"
            text={detail.htmlUrl}
            url={detail.htmlUrl}
          />
        </View>
      </View>
      <Divider color={palette.stroke} />
      <ScrollView
        style={styles.flex}
        contentContainerStyle={styles.body}
        showsVerticalScrollIndicator={false}>
        <View style={styles.statusRow}>
          <StatusDot
            color={palette.status(detail.statusKind)}
            size={7}
          />
          <Text
            allowFontScaling={false}
            style={[
              font(12.5, fontScale, { color: palette.ink }),
              styles.statusText,
            ]}>
            {detail.statusText}
          </Text>
        </View>
        {detail.statusDetail ? (
          <View
            style={[
              styles.errorBox,
              {
                backgroundColor: palette.dangerTint,
                borderColor: palette.errorBorder,
              },
            ]}>
            <Text
              allowFontScaling={false}
              style={font(11.5, fontScale, {
                color: palette.ink,
                height: 1.4,
              })}>
              {detail.statusDetail}
            </Text>
          </View>
        ) : null}
        <View style={styles.infoBlock}>
          <InfoLine label="默认分支" value={detail.defaultBranch} />
          <InfoLine label="上游仓库" value={detail.upstreamName ?? '—'} />
          <InfoLine label="语言" value={detail.language ?? '—'} />
          <InfoLine label="Stars" value={String(detail.stars)} />
          <InfoLine label="最新提交" value={detail.latestCommit ?? '—'} />
        </View>
        {detail.homepage ? (
          <Pressable
            accessibilityRole="link"
            onPress={() => {
              if (detail.homepage) {
                void openUrl(detail.homepage);
              }
            }}>
            <Text
              allowFontScaling={false}
              style={[
                font(12, fontScale, { color: palette.accent }),
                styles.homepage,
              ]}>
              {detail.homepageLabel ?? detail.homepage}
            </Text>
          </Pressable>
        ) : null}
      </ScrollView>
      <Divider color={palette.stroke} />
      <View style={styles.footer}>
        <Button
          label="打开"
          icon="square-arrow-out-up-right"
          expand
          onPressed={() => void openUrl(detail.htmlUrl)}
        />
        <View style={styles.gap} />
        <Button
          label="检查"
          icon="refresh-cw"
          expand
          busy={detail.busyCheck}
          onPressed={disabled ? null : () => controller.checkSingle(detail.id)}
        />
        <View style={styles.gap} />
        <Button
          label="同步"
          icon="git-fork"
          tone="accent"
          expand
          busy={detail.busySync}
          onPressed={disabled ? null : () => controller.syncSingle(detail.id)}
        />
      </View>
    </BottomSheet>
  );
}

function InfoLine({ label, value }: { label: string; value: string }) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <View style={styles.infoLine}>
      <Text
        allowFontScaling={false}
        style={[font(12, fontScale, { color: palette.muted }), { width: 76 }]}>
        {label}
      </Text>
      <Text
        allowFontScaling={false}
        style={[font(12.5, fontScale, { color: palette.ink }), styles.flex]}>
        {value}
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  flex: {
    flex: 1,
  },
  header: {
    paddingLeft: 16,
    paddingRight: 8,
    paddingTop: 2,
    paddingBottom: 10,
  },
  titleRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  title: {
    flex: 1,
    marginLeft: 8,
  },
  badge: {
    height: 18,
    borderRadius: 9,
    paddingHorizontal: 7,
    alignItems: 'center',
    justifyContent: 'center',
    marginLeft: 6,
  },
  description: {
    marginTop: 2,
  },
  addresses: {
    marginTop: 8,
  },
  addressRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: 4,
  },
  statusRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  statusText: {
    marginLeft: 7,
  },
  errorBox: {
    marginTop: 10,
    borderRadius: 6,
    borderWidth: 1,
    padding: 10,
  },
  infoBlock: {
    marginTop: 10,
  },
  infoLine: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    paddingVertical: 5,
  },
  homepage: {
    marginTop: 12,
  },
  body: {
    padding: 16,
  },
  footer: {
    flexDirection: 'row',
    padding: 12,
  },
  gap: {
    width: 8,
  },
});
