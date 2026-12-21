// The orientation a screenshot build holds. The iPad's boards are drawn in landscape (1180 × 820 points) and the simulator starts
// upright, so a build made with EXPO_PUBLIC_E2E=1 and EXPO_PUBLIC_E2E_ORIENTATION=landscape|portrait turns the window at launch.
// This module is reached only from the launch hook and the proof runs, behind `process.env.EXPO_PUBLIC_E2E === '1'`: a normal build
// holds none of it, and the app turns with the device as iOS decides.
import { OrientationLock, lockAsync } from 'expo-screen-orientation';
import { Dimensions } from 'react-native';

export type HeldOrientation = 'landscape' | 'portrait';

/** The orientation the build asks for, or none when the variable is absent or is not one of the two. */
export function orientationOf(value: string | undefined): HeldOrientation | null {
  return value === 'landscape' || value === 'portrait' ? value : null;
}

/** Whether a window of this size is in the orientation asked for. */
export function shaped(orientation: HeldOrientation, size: { width: number; height: number }): boolean {
  return orientation === 'landscape' ? size.width > size.height : size.height > size.width;
}

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/**
 * Turns the window and keeps it there. It resolves with how long the window took to take the new shape, or null when it did not
 * within `ms` (the system may refuse a lock while the app can be resized).
 */
export async function hold(orientation: HeldOrientation, ms = 5000): Promise<number | null> {
  const start = Date.now();
  await lockAsync(orientation === 'landscape' ? OrientationLock.LANDSCAPE : OrientationLock.PORTRAIT_UP);
  while (Date.now() - start < ms) {
    if (shaped(orientation, Dimensions.get('window'))) return Date.now() - start;
    await sleep(50);
  }
  return null;
}

/** The build's own orientation, from EXPO_PUBLIC_E2E_ORIENTATION: inlined when the bundle is made, so it is set at build time. */
export const buildOrientation: HeldOrientation | null = orientationOf(process.env.EXPO_PUBLIC_E2E_ORIENTATION);
