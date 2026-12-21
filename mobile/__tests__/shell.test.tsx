import { Text } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import { WIDE_FROM, shellFor } from '../src/model/layout';
import { WidthSwitch } from '../src/shell/switch';

let mockWidth = 393;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }),
}));

function shown(): string {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(<WidthSwitch tabs={<Text>tabs</Text>} sidebar={<Text>sidebar</Text>} />);
  });
  return JSON.stringify(tree.toJSON());
}

describe('the shell chooses by the width of the window', () => {
  it('gives the iPhone four tabs and the iPad its sidebar', () => {
    expect(shellFor(393)).toBe('tabs');
    expect(shellFor(1180)).toBe('sidebar');
  });

  it('switches exactly at the breakpoint, so split view and rotation follow the window', () => {
    expect(shellFor(WIDE_FROM - 1)).toBe('tabs');
    expect(shellFor(WIDE_FROM)).toBe('sidebar');
    // An iPad in a third of the screen is as narrow as a phone; an iPhone turned on its side is wide enough.
    expect(shellFor(320)).toBe('tabs');
    expect(shellFor(874)).toBe('sidebar');
  });

  it('draws the side the width asks for', () => {
    mockWidth = 393;
    expect(shown()).toContain('tabs');
    mockWidth = 820;
    expect(shown()).toContain('sidebar');
    mockWidth = WIDE_FROM - 1;
    expect(shown()).toContain('tabs');
  });
});
