import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { parsePlan } from '../src/e2e/plan';

describe('the screenshots launch hook', () => {
  it('reads a route and a work, and nothing else', () => {
    expect(parsePlan('{"route":"/biblioteca","work":"tidewater","other":1}')).toEqual({ route: '/biblioteca', work: 'tidewater' });
    expect(parsePlan('{"route":"biblioteca"}')).toEqual({});
    expect(parsePlan('not json')).toEqual({});
    expect(parsePlan('null')).toEqual({});
    expect(parsePlan('{"scheme":"dark"}')).toEqual({ scheme: 'dark' });
    expect(parsePlan('{"scheme":"sepia"}')).toEqual({});
    expect(parsePlan('{"pair":"{\\"app\\":\\"vivarium\\"}","route":"/ajustes"}')).toEqual({ pair: '{"app":"vivarium"}', route: '/ajustes' });
    expect(parsePlan('{"pair":4}')).toEqual({});
  });

  it('is reached only behind the build-time flag', () => {
    const layout = readFileSync(join(__dirname, '../src/app/_layout.tsx'), 'utf8');
    const reads = layout.split('\n').filter((line) => line.includes("e2e/launch"));
    expect(reads).toHaveLength(1);
    expect(reads[0]).toContain("process.env.EXPO_PUBLIC_E2E === '1'");
    for (const file of ['index.tsx', '(shell)/_layout.tsx']) {
      expect(readFileSync(join(__dirname, '../src/app', file), 'utf8')).not.toContain('e2e');
    }
  });

  it('keeps the writing screen\'s launch, with its proof runs, behind the same flag', () => {
    const folder = join(__dirname, '../src/features/writing');
    const screen = readFileSync(join(folder, 'Write.tsx'), 'utf8');
    const start = screen.indexOf("process.env.EXPO_PUBLIC_E2E === '1'");
    expect(start).toBeGreaterThan(0);
    // Every read of the launch sits in the one expression the flag guards.
    const reads = [...screen.matchAll(/\.\.\/e2e\//g)].map((match) => match.index ?? 0);
    // Named twice: the require and its type.
    expect(reads).toHaveLength(2);
    for (const at of reads) expect(at - start).toBeLessThan(700);
    // The screen's other pieces reach it through no other door. `cover-sources.ts` guards its own planted picture.
    const others = readdirSync(folder).filter((name) => name !== 'Write.tsx' && name !== 'cover-sources.ts');
    for (const name of others) expect(readFileSync(join(folder, name), 'utf8')).not.toContain('/e2e/');
  });
});
