// E162: a moment that is not a day is said back before it is saved, and the Chronology draws the rough one soft.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { editInput, openProperty, openRootView } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { DISPUTA, inTimeline, openTimeline } from '../support/timeline.mjs';
import { eventually, page } from '../support/ui.mjs';

// P6: a moment is a property of the root, written in its detail.
const WHEN = 'vv-value-moment ki-input';

const line = (browser) => browser.execute(() => document.querySelector('vv-value-moment .understood')?.textContent.trim() ?? '');

const chip = (browser, name) => browser.execute((name) => {
  const event = [...document.querySelectorAll('vv-timeline .vv-event')].find((item) => item.querySelector('.name').textContent.trim() === name);
  return event && { soft: event.querySelector('button').classList.contains('soft'), tick: event.querySelector('.tick')?.textContent.trim() ?? '' };
}, name);

test('E162 · «hacia 1920» is said back as understood, saved as written and drawn soft with its year', () => inTimeline(async (browser, space) => {
  await openTimeline(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-event button')]
    .find((button) => button.textContent.includes('La disputa')).dispatchEvent(new MouseEvent('dblclick', { bubbles: true })));
  await openRootView(browser, 'La disputa');
  await openProperty(browser, 'Cuándo');
  await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), WHEN), Boolean, { message: 'the moment field' });
  await editInput(browser, WHEN, 'cuando llovía');
  await eventually(() => line(browser), (said) => said === 'Se guarda como texto y no sale en la Cronología.', { message: 'what is not understood' });
  await editInput(browser, WHEN, 'hacia 1920');
  await eventually(() => line(browser), (said) => said === 'Se entiende: hacia 1920', { message: 'what was understood' });
  await eventually(() => browser.execute(() => document.querySelector('vv-property-list .understood')?.textContent.trim() ?? ''), (said) => said === 'Se entiende: hacia 1920', { message: 'said on its row too' });
  await eventually(() => text(space, DISPUTA), (source) => source.includes('hacia 1920'), { message: 'the words saved' });
  await openTimeline(browser);
  const drawn = await eventually(() => chip(browser, 'La disputa'), (value) => value?.soft, { message: 'the soft event' });
  assert.equal(drawn.tick, '1920');
  // The scale the dates ask for can be changed by hand (P17).
  await page(browser, 'click', 'Siglos', null);
  await eventually(() => chip(browser, 'La disputa'), (value) => value?.tick === 'siglo XX', { message: 'the mark in centuries' });
}));
