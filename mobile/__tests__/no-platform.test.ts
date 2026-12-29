// E106: nothing the app says names a publishing platform. The words of the Mac, the iPhone and the iPad are read here as they
// are written, whichever screen says them: marking a part published, the Calendar and copying the text among them.
import { es } from '@ui/copy/es';

import * as phone from '../src/model/copy';

const PLATFORMS = /wattpad|ao3|archive of our own|inkitt|medium\.com|substack|kindle|amazon|wordpress|royal road|tapas/i;

const said = (value: unknown): string[] => {
  if (typeof value === 'string') return [value];
  if (value === null || typeof value !== 'object') return [];
  return Object.values(value).flatMap(said);
};

describe('E106 · no platform is named', () => {
  it('in any of the words of the app', () => {
    expect([...said(es), ...said(phone)].filter((words) => PLATFORMS.test(words))).toEqual([]);
  });

  it('where she marks a part published, the app says that she publishes it herself', () => {
    expect(said(es)).toContain('Vivarium no publica por ti. Hazlo donde sueles publicar y vuelve aquí para marcarla.');
  });
});
