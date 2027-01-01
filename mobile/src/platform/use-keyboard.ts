// The keyboard of the device, for whatever stands over it.
import { useEffect, useRef, useState } from 'react';
import { Animated, Dimensions, Easing, Keyboard, Platform } from 'react-native';

/** The keyboard's height over the bottom of the window, animated as the keyboard moves, and whether it is up. */
export function useKeyboard() {
  const height = useRef(new Animated.Value(0)).current;
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (Platform.OS !== 'ios') return undefined;
    const move = (to: number, duration: number) => {
      setShown(to > 0);
      Animated.timing(height, { toValue: to, duration, easing: Easing.bezier(0.25, 0.1, 0.25, 1), useNativeDriver: false }).start();
    };
    const change = Keyboard.addListener('keyboardWillChangeFrame', (event) => {
      const { screenY, height: size } = event.endCoordinates;
      const window = Dimensions.get('window').height;
      // A keyboard that floats or is split does not sit on the bottom edge: the text keeps all its room.
      move(screenY + size >= window - 1 ? Math.max(0, window - screenY) : 0, event.duration ?? 250);
    });
    const hide = Keyboard.addListener('keyboardWillHide', (event) => move(0, event.duration ?? 250));
    return () => {
      change.remove();
      hide.remove();
    };
  }, [height]);
  return { height, shown };
}
