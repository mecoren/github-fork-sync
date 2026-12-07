import type { ReactNode } from 'react';
import { ScrollView, StyleSheet, Text, View } from 'react-native';
import type { ThemePref } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import { openUrl } from '../../platform/effects';
import { metrics } from '../../theme/mobileMetrics';
import { useGfsTheme } from '../ThemeProvider';
import { Button } from '../widgets/Button';
import { Card } from '../widgets/Surface';
import { Segmented } from '../widgets/Segmented';
import { Icon } from '../widgets/Icon';

function SettingCard({
  title,
  description,
  children,
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  const { palette, fontScale, font } = useGfsTheme();
  return (
    <Card padding={14} radius={metrics.smallCardRadius} style={styles.card}>
      <Text
        allowFontScaling={false}
        style={font(13, fontScale, { color: palette.ink })}>
        {title}
      </Text>
      <Text
        allowFontScaling={false}
        style={[
          font(12, fontScale, { color: palette.muted }),
          styles.description,
        ]}>
        {description}
      </Text>
      <View style={styles.control}>{children}</View>
    </Card>
  );
}

export function SettingsPage({ controller }: { controller: AppController }) {
  const { palette, fontScale, font } = useGfsTheme();
  const theme = useAppStore(state => state.meta?.theme ?? 'system');
  const scale = useAppStore(state => state.meta?.fontScale ?? 1);
  const concurrency = useAppStore(state => state.meta?.concurrency ?? 4);
  const fixture = useAppStore(state => state.meta?.fixture ?? false);
  const version = useAppStore(state => state.version);

  const scaleKey =
    Math.abs(scale - 1.1) < 0.01
      ? '1.1'
      : Math.abs(scale - 1.25) < 0.01
        ? '1.25'
        : '1.0';
  const concurrencyKey =
    concurrency >= 8 ? '8' : concurrency >= 4 ? '4' : '2';

  return (
    <ScrollView
      style={styles.page}
      contentContainerStyle={styles.content}
      showsVerticalScrollIndicator={false}>
      <SettingCard
        title="外观"
        description="跟随系统时会随设备亮暗模式自动切换。">
        <Segmented
          segments={[
            { key: 'system', label: '跟随系统', icon: 'monitor' },
            { key: 'light', label: '亮', icon: 'sun' },
            { key: 'dark', label: '暗', icon: 'moon' },
          ]}
          selected={theme}
          onSelected={key => controller.setTheme(key as ThemePref)}
        />
      </SettingCard>
      <View style={styles.gap} />
      <SettingCard
        title="字号缩放"
        description="按比例缩放全部文本，与桌面端使用同一套字号阶梯。">
        <Segmented
          segments={[
            { key: '1.0', label: '100%' },
            { key: '1.1', label: '110%' },
            { key: '1.25', label: '125%' },
          ]}
          selected={scaleKey}
          onSelected={key => controller.setFontScale(Number(key))}
        />
      </SettingCard>
      <View style={styles.gap} />
      <SettingCard
        title="并发数"
        description="检查与同步时同时进行的网络请求数量。">
        <Segmented
          segments={[
            { key: '2', label: '2' },
            { key: '4', label: '4' },
            { key: '8', label: '8' },
          ]}
          selected={concurrencyKey}
          onSelected={key => controller.setConcurrency(Number(key))}
        />
      </SettingCard>
      <View style={styles.gap} />
      <Card padding={14} radius={metrics.smallCardRadius} style={styles.card}>
        <View style={styles.aboutTitle}>
          <Icon name="book" size={18} color={palette.accent} />
          <Text
            allowFontScaling={false}
            style={[
              font(13, fontScale, { color: palette.ink }),
              styles.aboutText,
            ]}>
            关于
          </Text>
        </View>
        <Text
          allowFontScaling={false}
          style={[
            font(12.5, fontScale, { color: palette.ink }),
            styles.aboutLine,
          ]}>
          GitHub Fork 同步 {version}
        </Text>
        <Text
          allowFontScaling={false}
          style={[
            font(11.5, fontScale, { color: palette.muted }),
            styles.aboutLine,
          ]}>
          React Native 移动端 · 与 GPUI 桌面端共享 Rust 核心
        </Text>
        {fixture ? (
          <Text
            allowFontScaling={false}
            style={[
              font(11.5, fontScale, { color: palette.warning }),
              styles.aboutLine,
            ]}>
            演示模式：500 条模拟仓库，检查与同步为本地模拟
          </Text>
        ) : null}
        <View style={styles.docs}>
          <Button
            label="GitHub API 文档"
            icon="square-arrow-out-up-right"
            onPressed={() =>
              void openUrl('https://docs.github.com/rest')
            }
          />
        </View>
      </Card>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  page: {
    flex: 1,
  },
  content: {
    padding: metrics.pagePadding,
    paddingBottom: 24,
  },
  card: {
    alignSelf: 'stretch',
  },
  description: {
    marginTop: 2,
  },
  control: {
    marginTop: 8,
  },
  gap: {
    height: 10,
  },
  aboutTitle: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  aboutText: {
    marginLeft: 8,
  },
  aboutLine: {
    marginTop: 2,
  },
  docs: {
    marginTop: 10,
    flexDirection: 'row',
  },
});
