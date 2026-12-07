import {
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import {
  Animated,
  Modal,
  PanResponder,
  Pressable,
  StyleSheet,
  useWindowDimensions,
  View,
} from 'react-native';
import { SHEET_DURATION, easeMove } from '../../theme/motion';
import { useGfsTheme } from '../ThemeProvider';

export interface BottomSheetProps {
  visible: boolean;
  onClose: () => void;
  children: ReactNode;
  maxHeightFactor?: number;
  height?: number;
  radius?: number;
  background?: 'flyout' | 'surface';
  showHandle?: boolean;
}

/**
 * 移动端底部抽屉：220ms ease_move 滑入，头部下拉关闭，遮罩点击关闭。
 * 没有使用第三方抽屉库，避免额外原生依赖；内容滚动与下拉手势分离。
 */
export function BottomSheet({
  visible,
  onClose,
  children,
  maxHeightFactor = 0.78,
  height,
  radius,
  background = 'flyout',
  showHandle = true,
}: BottomSheetProps) {
  const { palette, reduceMotion } = useGfsTheme();
  const { height: screenHeight } = useWindowDimensions();
  const [mounted, setMounted] = useState(visible);
  const mountedRef = useRef(visible);
  const progress = useRef(new Animated.Value(visible ? 1 : 0)).current;
  const dragY = useRef(new Animated.Value(0)).current;
  const closeRef = useRef(onClose);
  closeRef.current = onClose;

  useEffect(() => {
    if (visible) {
      if (!mountedRef.current) {
        mountedRef.current = true;
        setMounted(true);
      }
      dragY.setValue(0);
      if (reduceMotion) {
        progress.setValue(1);
      } else {
        Animated.timing(progress, {
          toValue: 1,
          duration: SHEET_DURATION,
          easing: easeMove,
          useNativeDriver: true,
        }).start();
      }
    } else if (mountedRef.current) {
      Animated.timing(progress, {
        toValue: 0,
        duration: reduceMotion ? 0 : SHEET_DURATION,
        easing: easeMove,
        useNativeDriver: true,
      }).start(({ finished }) => {
        if (finished) {
          mountedRef.current = false;
          setMounted(false);
        }
      });
    }
  }, [dragY, progress, reduceMotion, visible]);

  const pan = useRef(
    PanResponder.create({
      onMoveShouldSetPanResponder: (_, gesture) =>
        gesture.dy > 4 && Math.abs(gesture.dy) > Math.abs(gesture.dx),
      onPanResponderMove: (_, gesture) => {
        dragY.setValue(Math.max(0, gesture.dy));
      },
      onPanResponderRelease: (_, gesture) => {
        if (gesture.dy > 100 || gesture.vy > 0.8) {
          closeRef.current();
        } else {
          Animated.spring(dragY, {
            toValue: 0,
            useNativeDriver: true,
            bounciness: 0,
            speed: 20,
          }).start();
        }
      },
    }),
  ).current;

  if (!mounted) {
    return null;
  }

  const translateY = Animated.add(
    progress.interpolate({
      inputRange: [0, 1],
      outputRange: [screenHeight, 0],
    }),
    dragY,
  );
  const sheetRadius = radius ?? 8;
  const body =
    background === 'surface' ? palette.surface : palette.menuBackground;

  return (
    // 用 Modal 承载抽屉：遮罩必须盖住顶栏与底部导航（页面内的 absoluteFill
    // 只能覆盖内容区），同时系统返回键也能正确关闭。
    <Modal
      visible={mounted}
      transparent
      statusBarTranslucent
      navigationBarTranslucent
      animationType="none"
      onRequestClose={closeRef.current}>
      <View style={StyleSheet.absoluteFill}>
        <Animated.View
          style={[
            StyleSheet.absoluteFill,
            { backgroundColor: palette.overlayScrim, opacity: progress },
          ]}>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel="关闭"
            style={StyleSheet.absoluteFill}
            onPress={onClose}
          />
        </Animated.View>
        <Animated.View
          accessibilityViewIsModal
          style={[
            styles.surface,
            {
              maxHeight: height ?? screenHeight * maxHeightFactor,
              height,
              marginHorizontal: 8,
              marginBottom: 8,
              borderRadius: sheetRadius,
              backgroundColor: body,
              borderColor: palette.stroke,
              transform: [{ translateY }],
            },
          ]}>
          <View
            {...pan.panHandlers}
            style={styles.handleArea}
            accessibilityRole="adjustable">
            {showHandle ? (
              <View
                style={[
                  styles.handle,
                  { backgroundColor: palette.strokeStrong },
                ]}
              />
            ) : null}
          </View>
          {children}
        </Animated.View>
      </View>
    </Modal>
  );
}

const styles = StyleSheet.create({
  surface: {
    position: 'absolute',
    left: 0,
    right: 0,
    bottom: 0,
    borderWidth: 1,
    overflow: 'hidden',
  },
  handleArea: {
    height: 20,
    alignItems: 'center',
    justifyContent: 'center',
  },
  handle: {
    width: 36,
    height: 4,
    borderRadius: 2,
  },
});
