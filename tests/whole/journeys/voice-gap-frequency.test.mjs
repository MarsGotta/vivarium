// gdd:voicefreq-1
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { launchVoice, makeVoiceSpace } from '../support/voice.mjs';
import { removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { page, waitForLibrary } from '../support/ui.mjs';

const CUT = ', como hacía su padre,';
const CHAPTERS = 'tidewater/branches/ep3-harvest-festival';
const branch = (level, title, order, status, body) => `---\ntype: Branch\nx-vivarium-level: ${level}\nstatus: ${status}\nx-vivarium-order: ${order}\n${level === 'chapter' ? `x-vivarium-number: ${order}\n` : ''}---\n\n${body}\n`;

test('voicefreq-1 · a gap counts its part to cut in the latest chapter and compares it with the one before', async () => {
  const space = makeVoiceSpace();
  let app;
  try {
    // Chapter 4 has one published part with the phrase three times; chapter 5's published part has it twice.
    mkdirSync(path.join(space, CHAPTERS, 'ch-04-nora'), { recursive: true });
    writeFileSync(path.join(space, CHAPTERS, 'ch-04-nora/branch.md'), branch('chapter', 'Nora', 4, 'draft', 'Nora espera.'));
    writeFileSync(path.join(space, CHAPTERS, 'ch-04-nora/part-1.md'), branch('part', 'El faro', 1, 'stable', `Entró${CUT} y salió${CUT} y volvió${CUT} sin nada.`));
    writeFileSync(path.join(space, CHAPTERS, 'ch-05-iris/part-1.md'), branch('part', 'La verja', 1, 'stable', `Iris miró${CUT} y calló${CUT} despacio.`));
    app = await launchVoice(space);
    await waitForLibrary(app.browser);
    const before = snapshot(space);
    await page(app.browser, 'click', 'Tu voz', 'library');
    await waitForText(app.browser, '2 veces en el capítulo 5 · baja desde el 4');
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'looking at the voice changes no file');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
