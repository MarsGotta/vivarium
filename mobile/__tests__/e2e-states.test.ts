// The states of the screenshot build: read from the plan, and no part of the app she uses.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { parsePlan } from '../src/e2e/plan';

const source = (path: string) => readFileSync(join(__dirname, '../src', path), 'utf8');

describe('the states of the screenshot build', () => {
  it('reads the copy, the made-up device, the Welcome and the probe, and nothing else', () => {
    const text = JSON.stringify({ cloud: { cloudStatus: '{}' }, record: 'denied', welcome: true, probe: { pdf: 'a.pdf', sound: 'b.caf' } });
    expect(parsePlan(text)).toEqual(JSON.parse(text));
    expect(parsePlan('{"record":"loud","welcome":"yes","cloud":4}')).toEqual({});
  });

  it('a release build has no step: the hook is nothing without the build-time flag', () => {
    expect(process.env.EXPO_PUBLIC_E2E).toBeUndefined();
    const { useLaunchStep } = require('../src/platform/launch-step') as typeof import('../src/platform/launch-step');
    const run = jest.fn();
    expect(useLaunchStep('cloud', run)).toBeUndefined();
    expect(run).not.toHaveBeenCalled();
  });

  it('reaches the made-up device only behind the flag', () => {
    const device = source('platform/device.ts');
    expect(device.split('\n').filter((line) => line.includes('e2e/'))).toHaveLength(1);
    expect(device).toContain("process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../e2e/states')");
    expect(source('app/_layout.tsx')).not.toContain('e2e/states');
  });
});
