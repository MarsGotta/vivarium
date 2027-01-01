import { WIDE_FROM, shellFor } from '../src/platform/layout';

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
});
