import { KiIcon } from '@kimen/react-native/ki-icon';
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { useMemo } from 'react';

import { selectVivariumTheme } from '../theme/vivarium-theme';
import './icons';

interface IconProps {
  readonly name: string;
  /** Edge in points, as the board draws it (16, 22, 25...). */
  readonly size: number;
  readonly color: string;
}

/**
 * A Kimen glyph at the size and colour a board asks for. `KiIcon` takes its edge from the theme's `sm`, `md` and `lg`
 * sizes and its ink from the text colour, so the drawing's own size and colour go in through the provider's tokens.
 */
export function Icon({ name, size, color }: IconProps) {
  const tokens = useMemo(() => ({ 'ki-icon-size-md': size, 'ki-text-high-em': color }), [size, color]);
  return (
    <KimenThemeProvider theme={selectVivariumTheme} tokens={tokens}>
      <KiIcon name={name} size="md" />
    </KimenThemeProvider>
  );
}
