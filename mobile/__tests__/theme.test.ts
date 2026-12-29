import { parseColor, luma } from '../src/theme/color';
import { VIVARIUM_THEME, selectVivariumTheme, toVivarium, vivariumGroup } from '../src/theme/vivarium-theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import tokenFile from '../src/theme/vivarium-tokens.json';

describe("Vivarium's Kimen theme", () => {
  it('identifies itself as an application-owned theme and takes the CSS values for the tokens it re-maps', () => {
    const light = selectVivariumTheme({ scheme: 'light' });
    const dark = selectVivariumTheme({ scheme: 'dark' });
    expect((light as unknown as { identity: string }).identity).toBe(VIVARIUM_THEME);
    expect(light.tokens['ki-surface-s1']).toBe(tokenFile.light['--ki-surface-s1']);
    expect(light.tokens['ki-text-high-em']).toBe(tokenFile.light['--ki-text-high-em']);
    expect(dark.tokens['ki-surface-s1']).toBe(tokenFile.dark['--ki-surface-s1']);
    expect(dark.tokens['ki-text-high-em']).toBe(tokenFile.dark['--ki-text-high-em']);
  });

  it('turns the reference theme orange into moss and its warm greys into Vivarium greys, in both schemes', () => {
    const moss = parseColor(toVivarium('#bc4c26', 'light'));
    expect(moss && moss.g > moss.r && moss.g > moss.b).toBe(true);
    const mossDark = parseColor(toVivarium('#c5735a', 'dark'));
    expect(mossDark && mossDark.g > mossDark.r).toBe(true);
    // A grey the CSS never names follows the lightness of the greys it does.
    const grey = parseColor(toVivarium('#d0ccc4', 'light'));
    expect(grey && Math.abs(luma(grey) - luma({ r: 208, g: 204, b: 196, a: 1 })) < 0.06).toBe(true);
    // Success, danger and warning stay Kimen's own, as on the Mac.
    expect(toVivarium('#409b3f', 'light')).toBe('#409b3f');
    expect(toVivarium('#c21a45', 'light')).toBe('#c21a45');
  });

  it('keeps the alpha of a colour and writes it back', () => {
    expect(toVivarium('rgba(188, 76, 38, 0.12)', 'light').length).toBe(9);
    expect(toVivarium('#00000000', 'light')).toBe('#00000000');
  });

  it('converts the token groups of a component and keeps their own identity', () => {
    const group = vivariumGroup(button);
    expect((group as unknown as { identity: string }).identity).toBe(VIVARIUM_THEME);
    const own = group.select({ scheme: 'light' }) as Record<string, unknown>;
    const reference = button.select({ scheme: 'light' }) as Record<string, unknown>;
    // The orange focus ring is now moss; a number is untouched.
    expect(own['ki-button-focus-ring-color']).not.toBe(reference['ki-button-focus-ring-color']);
    expect(own['ki-button-md-height']).toBe(reference['ki-button-md-height']);
  });

  it('draws the interface in the system font and prose in Literata', () => {
    const theme = selectVivariumTheme({ scheme: 'light' });
    expect(theme.typography['body-1'].fontFamily).toBe('System');
    expect(theme.typography['display-1'].fontFamily).toBe('Literata18_400Regular');
  });
});
