import { useEffect, useRef, useState } from 'react';
import {
  Animated,
  BackHandler,
  StyleSheet,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import type { Page } from '../../bridge/dto';
import type { AppController } from '../../state/controller';
import { useAppStore } from '../../state/store';
import {
  PAGE_ENTER_DURATION,
  PAGE_ENTER_OFFSET,
  easeOutCubic,
} from '../../theme/motion';
import { useGfsTheme } from '../ThemeProvider';
import { layoutClass } from '../../theme/layout';
import { ReposPage } from '../repos/ReposPage';
import { SettingsPage } from '../settings/SettingsPage';
import { TokensPage } from '../tokens/TokensPage';
import { BottomNav } from './BottomNav';
import { Dialog } from './Dialog';
import { NavRail } from './NavRail';
import { StatusBar } from './StatusBar';
import { Toast } from './Toast';
import { TokenMenuSheet } from './TokenMenuSheet';
import { TopBar } from './TopBar';

const pageOrder: Page[] = ['repos', 'tokens', 'settings'];

export function AppShell({ controller }: { controller: AppController }) {
  const { palette, reduceMotion } = useGfsTheme();
  const insets = useSafeAreaInsets();
  const { width } = useWindowDimensions();
  // 与 Compose/Flutter 相同的三档：手机底栏、平板 rail、宽屏导航+详情侧栏。
  const tier = layoutClass(width);
  const expanded = tier === 'expanded';
  const showRail = tier !== 'compact';
  const page = useAppStore(state => state.meta?.page ?? 'repos');
  const dialog = useAppStore(state => state.meta?.dialog ?? null);
  const menu = useAppStore(state => state.meta?.menu ?? null);
  const tokenMenuOpen = useAppStore(
    state => state.meta?.tokenMenuOpen ?? false,
  );
  const toast = useAppStore(state => state.meta?.toast ?? null);
  const localSheetOpen = useAppStore(state => state.localSheetOpen);
  const [visited, setVisited] = useState<Set<Page>>(new Set([page]));
  const enter = useRef(new Animated.Value(reduceMotion ? 1 : 0)).current;

  useEffect(() => {
    setVisited(current => {
      if (current.has(page)) {
        return current;
      }
      const next = new Set(current);
      next.add(page);
      return next;
    });
    if (reduceMotion) {
      enter.setValue(1);
      return;
    }
    enter.setValue(0);
    Animated.timing(enter, {
      toValue: 1,
      duration: PAGE_ENTER_DURATION,
      easing: easeOutCubic,
      useNativeDriver: true,
    }).start();
  }, [enter, page, reduceMotion]);

  useEffect(() => {
    const subscription = BackHandler.addEventListener(
      'hardwareBackPress',
      () => {
        if (dialog) {
          controller.closeDialog();
          return true;
        }
        if (menu) {
          controller.closeTableMenu();
          return true;
        }
        if (tokenMenuOpen) {
          controller.closeTokenMenu();
          return true;
        }
        return false;
      },
    );
    return () => subscription.remove();
  }, [controller, dialog, menu, tokenMenuOpen]);

  const pageStyle = {
    opacity: enter.interpolate({
      inputRange: [0, 1],
      outputRange: [0.4, 1],
    }),
    transform: [
      {
        translateY: enter.interpolate({
          inputRange: [0, 1],
          outputRange: [PAGE_ENTER_OFFSET, 0],
        }),
      },
    ],
  };

  return (
    <View style={[styles.root, { backgroundColor: palette.background }]}>
      <View
        style={[
          styles.body,
          {
            paddingTop: insets.top,
            paddingLeft: insets.left,
            paddingRight: insets.right,
          },
        ]}>
        <TopBar controller={controller} />
        <View style={styles.contentRow}>
          {showRail ? (
            <NavRail controller={controller} expanded={expanded} />
          ) : null}
          <View style={styles.contentColumn}>
            <View style={styles.pageArea}>
              {pageOrder
                .filter(key => visited.has(key))
                .map(key => (
                  <Animated.View
                    key={key}
                    pointerEvents={key === page ? 'auto' : 'none'}
                    style={[
                      StyleSheet.absoluteFill,
                      key === page ? pageStyle : styles.hiddenPage,
                    ]}>
                    {key === 'repos' ? (
                      <ReposPage controller={controller} expanded={expanded} />
                    ) : null}
                    {key === 'tokens' ? (
                      <TokensPage controller={controller} />
                    ) : null}
                    {key === 'settings' ? (
                      <SettingsPage controller={controller} />
                    ) : null}
                  </Animated.View>
                ))}
            </View>
            <StatusBar />
          </View>
        </View>
        <TokenMenuSheet controller={controller} />
        {dialog ? (
          <Dialog
            dialog={dialog}
            onCancel={() => controller.closeDialog()}
            onConfirm={() => controller.confirmDialog()}
          />
        ) : null}
        {toast &&
        !localSheetOpen &&
        !dialog &&
        !menu &&
        !tokenMenuOpen ? (
          <Toast toast={toast} />
        ) : null}
      </View>
      {!showRail ? (
        <View
          style={{
            backgroundColor: palette.surface,
            paddingBottom: insets.bottom,
          }}>
          <BottomNav controller={controller} />
        </View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  root: {
    flex: 1,
  },
  body: {
    flex: 1,
  },
  contentRow: {
    flex: 1,
    flexDirection: 'row',
  },
  contentColumn: {
    flex: 1,
  },
  pageArea: {
    flex: 1,
  },
  hiddenPage: {
    display: 'none',
  },
});
