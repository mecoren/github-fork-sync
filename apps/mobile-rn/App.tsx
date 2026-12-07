import {
  Component,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import {
  ActivityIndicator,
  AppState,
  Dimensions,
  StatusBar,
  StyleSheet,
  Text,
  useColorScheme,
  View,
} from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { nativeCore } from './src/bridge/core';
import { AppController } from './src/state/controller';
import { useAppStore } from './src/state/store';
import { useReduceMotion } from './src/theme/motion';
import { paletteFor } from './src/theme/palette';
import { GfsThemeProvider } from './src/ui/ThemeProvider';
import { AppShell } from './src/ui/shell/AppShell';

class ErrorBoundary extends Component<
  { children: ReactNode },
  { error: Error | null }
> {
  state = { error: null as Error | null };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  render() {
    if (this.state.error) {
      return (
        <View style={styles.errorScreen}>
          <Text style={styles.errorTitle}>GitHub Fork 同步无法渲染</Text>
          <Text style={styles.errorBody}>{String(this.state.error)}</Text>
        </View>
      );
    }
    return this.props.children;
  }
}

function StartupError({ error }: { error: Error }) {
  return (
    <View style={styles.errorScreen}>
      <Text style={styles.errorTitle}>GitHub Fork 同步无法启动</Text>
      <Text style={styles.errorBody}>{String(error)}</Text>
    </View>
  );
}

export default function App() {
  const systemScheme = useColorScheme();
  const reduceMotion = useReduceMotion();
  const themePref = useAppStore(state => state.meta?.theme ?? 'system');
  const fontScale = useAppStore(state => state.meta?.fontScale ?? 1);
  const [controller, setController] = useState<AppController | null>(null);
  const [error, setError] = useState<Error | null>(null);
  const controllerRef = useRef<AppController | null>(null);

  useEffect(() => {
    const instance = new AppController(nativeCore);
    controllerRef.current = instance;
    try {
      instance.start(Dimensions.get('window').width);
      setController(instance);
    } catch (startupError) {
      setError(
        startupError instanceof Error
          ? startupError
          : new Error(String(startupError)),
      );
    }
    const appState = AppState.addEventListener('change', state => {
      if (state === 'active') {
        instance.refresh();
      }
    });
    const dimensions = Dimensions.addEventListener(
      'change',
      (event: { window: { width: number } }) => {
        instance.syncViewport(event.window.width);
      },
    );
    return () => {
      appState.remove();
      dimensions.remove();
      instance.dispose();
      controllerRef.current = null;
    };
  }, []);

  const effectiveTheme =
    themePref === 'system'
      ? systemScheme === 'dark'
        ? 'dark'
        : 'light'
      : themePref;
  const palette = paletteFor(effectiveTheme);
  const statusBarStyle =
    effectiveTheme === 'dark' ? 'light-content' : 'dark-content';

  useEffect(() => {
    try {
      nativeCore.setSystemBars(effectiveTheme === 'dark');
    } catch {
      // 系统栏适配失败不影响应用功能。
    }
  }, [effectiveTheme]);

  if (error) {
    return (
      <SafeAreaProvider>
        <StatusBar barStyle={statusBarStyle} />
        <StartupError error={error} />
      </SafeAreaProvider>
    );
  }

  if (!controller) {
    return (
      <SafeAreaProvider>
        <StatusBar barStyle={statusBarStyle} />
        <View
          style={[
            styles.loadingScreen,
            { backgroundColor: palette.background },
          ]}>
          <ActivityIndicator color={palette.accent} />
        </View>
      </SafeAreaProvider>
    );
  }

  return (
    <SafeAreaProvider>
      <StatusBar barStyle={statusBarStyle} />
      <GfsThemeProvider
        theme={effectiveTheme}
        fontScale={fontScale}
        reduceMotion={reduceMotion}>
        <ErrorBoundary>
          <AppShell controller={controller} />
        </ErrorBoundary>
      </GfsThemeProvider>
    </SafeAreaProvider>
  );
}

const styles = StyleSheet.create({
  loadingScreen: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  errorScreen: {
    flex: 1,
    backgroundColor: '#0b0d12',
    alignItems: 'center',
    justifyContent: 'center',
    padding: 24,
  },
  errorTitle: {
    color: '#eef2f9',
    fontSize: 16,
    marginBottom: 8,
  },
  errorBody: {
    color: '#9298a5',
    fontSize: 12,
    textAlign: 'center',
  },
});
