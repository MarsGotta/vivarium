// gdd:voicepending-1
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { later, pending, publish, waitForExit, withClose } from '../support/cycle-close.mjs';
import { CURRENT, pressIn, VOICE_FILES, writeVoice } from '../support/voice.mjs';
import { text } from '../support/space.mjs';
import { closeWork, eventually, page } from '../support/ui.mjs';

const TRAIT = 'Cortas la explicación después del gesto.';

const banners = (browser) => browser.execute(() => [...document.querySelectorAll('vv-voice .banner')].map((banner) => banner.innerText.replace(/\s+/g, ' ').trim()));

test('voicepending-1 · the voice proposals a close left are decided on Tu voz, through the close', () => withClose({
  review: 'close-voice', prepare: (space) => writeVoice(space, { polish: false }),
}, async ({ browser, space }) => {
  await publish(browser);
  await waitForText(browser, TRAIT);
  await later(browser);
  await waitForExit(browser);
  await closeWork(browser);
  // The library says it in words under its title, with the way to Tu voz (library-voice-pending-cue).
  await waitForText(browser, 'Tu voz tiene una propuesta del último cierre.');
  await page(browser, 'click', 'Verla', null);
  await waitForText(browser, 'Voz actual');
  // P14 and board Voz: a banner leads to the proposal's own page, where it is decided.
  const [first, ...rest] = await eventually(() => banners(browser), (found) => found.length > 0, { message: 'a banner for the proposal' });
  assert.equal(rest.length, 0);
  assert.ok(first.includes('1 propuesta del último cierre') && first.includes('«Cortas la explicación después del gesto»'), first);
  assert.equal(text(space, CURRENT), VOICE_FILES[CURRENT], 'nothing is written until the author decides');
  await pressIn(browser, 'Ver la propuesta');
  await waitForText(browser, 'Nada cambia hasta que decidas.');
  assert.equal(text(space, CURRENT), VOICE_FILES[CURRENT]);
  await pressIn(browser, 'Aceptar', 'vv-voice-proposal footer');
  await eventually(() => text(space, CURRENT), (source) => source.startsWith(VOICE_FILES[CURRENT]) && source.includes(TRAIT.replace(/\.$/, '')), { message: 'the trait written to the voice' });
  await eventually(() => pending(space).find(({ voice }) => voice)?.status, (status) => status === 'accepted', { message: 'the close records the decision' });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-voice-overview'))), Boolean, { message: 'back on Tu voz' });
  assert.deepEqual(await banners(browser), []);
}));
