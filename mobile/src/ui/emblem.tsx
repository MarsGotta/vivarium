// The app's emblem (design/logo/mark.svg) on its own dark ground, as the boards of the welcome and of bringing a space draw it.
import Svg, { G, Rect } from 'react-native-svg';

import { usePalette } from '../theme/palette';

const COLOURS = {
  light: { ground: '#1E201C', crown: '#FAFAF7', word: '#A0BEAA', edge: 'transparent' },
  dark: { ground: '#161714', crown: '#E6E5DD', word: '#88B897', edge: 'rgba(232, 231, 224, 0.17)' },
} as const;

/** The words of the tree, one bar each: x, y, width; the fourth is the one in moss. */
const BARS = [
  [37, 9, 26], [22, 23, 17], [43, 23, 33], [10, 37, 32], [46, 37, 14], [64, 37, 26], [19, 51, 21], [45.2, 51, 35],
] as const;
const MOSS = 3;

export function Emblem({ size = 56 }: { size?: number }) {
  const colours = COLOURS[usePalette().scheme];
  return (
    <Svg testID="emblem" width={size} height={size} viewBox="0 0 100 100" accessibilityElementsHidden>
      <Rect x={0.7} y={0.7} width={98.6} height={98.6} rx={22.4} fill={colours.ground} stroke={colours.edge} strokeWidth={1.4} />
      <G transform="translate(15 15) scale(0.7)">
        {BARS.map(([x, y, width], at) => (
          <Rect key={`${x}-${y}`} x={x} y={y} width={width} height={9.5} rx={4.75} fill={at === MOSS ? colours.word : colours.crown} />
        ))}
        <Rect x={45.2} y={51} width={9.5} height={42} rx={4.75} fill={colours.crown} />
      </G>
    </Svg>
  );
}
