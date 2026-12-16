// gdd:voicepending-1
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { later, pending, publish, waitForExit, withClose } from '../support/cycle-close.mjs';
import { CURRENT, VOICE_FILES, writeVoice } from '../support/voice.mjs';
import { text } from '../support/space.mjs';
import { closeWork, eventually, page } from '../support/ui.mjs';

const TRAIT = 'Cortas la explicación después del gesto.';

const alerts = (browser) => browser.execute(() => [...document.querySelectorAll('vv-voice ki-alert')].map((alert) => ({
  heading: alert.getAttribute('heading'), text: alert.textContent.replace(/\s+/g, ' ').trim(),
  actions: [...alert.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
})));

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
  const [first, ...rest] = await eventually(() => alerts(browser), (found) => found.length > 0, { message: 'an alert for the proposal' });
  assert.equal(rest.length, 0);
  assert.equal(first.heading, '1 propuesta del último cierre');
  assert.ok(first.text.includes('Añadir a la voz actual: «Cortas la explicación después del gesto».'));
  assert.deepEqual(first.actions, ['Aceptar', 'Rechazar']);
  assert.equal(text(space, CURRENT), VOICE_FILES[CURRENT], 'nothing is written until the author decides');
  await page(browser, 'click', 'Aceptar', null);
  await eventually(() => text(space, CURRENT), (source) => source.includes(`- ${TRAIT}`), { message: 'the trait written to the voice' });
  await eventually(() => alerts(browser), (found) => found.length === 0, { message: 'the alert leaves' });
  assert.equal(pending(space).find(({ voice }) => voice)?.status, 'accepted');
}));
