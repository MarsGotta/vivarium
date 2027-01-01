// A press with the pointer leaves WebKit's keyboard nowhere: Escape still closes what the press opened.
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { chooseFile } from '../support/canon.mjs';
import { openDeliveries } from '../support/deliveries.mjs';
import { INTERVIEW, inMaterial, openMaterial } from '../support/material.mjs';
import { inSearch, key, row, searchFor, shown, until } from '../support/search.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork } from '../support/ui.mjs';

/** Escape with the keyboard on nothing, which is where a press with the pointer leaves it. */
async function escapeFromNowhere(browser) {
  await browser.execute(() => document.activeElement?.blur());
  await key(browser, 'Escape');
}

const there = (browser, selector) => browser.execute((css) => document.querySelectorAll(css).length, selector);
const gone = (browser, selector) => eventually(() => there(browser, selector), (count) => count === 0, { message: `Escape closing ${selector}` });
const open = (browser, selector) => eventually(() => there(browser, selector), (count) => count > 0, { message: selector });

test('Escape closes the detail of a thing of the material with the keyboard nowhere', () => inMaterial(async (browser) => {
  await openMaterial(browser);
  await chooseFile(browser, 'Iris en el muelle.txt', Buffer.from(INTERVIEW), 'text/plain');
  await open(browser, 'vv-material-used');
  await escapeFromNowhere(browser);
  await gone(browser, 'vv-material-used');
}));

test('Escape closes the detail of a part in Entregas with the keyboard nowhere', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDeliveries(browser);
    await eventually(() => browser.execute(() => {
      document.querySelectorAll('vv-calendar .modes ki-segment')[1]?.shadowRoot.querySelector('button').click();
      const first = document.querySelector('vv-calendar .list .row');
      first?.click();
      return Boolean(first);
    }), Boolean, { message: 'a part of the list' });
    await open(browser, 'vv-calendar vv-delivery-detail');
    await escapeFromNowhere(browser);
    await gone(browser, 'vv-calendar vv-delivery-detail');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('E91 · under 900 px Escape closes the detail of a result with the keyboard nowhere', () => inSearch(async ({ browser }) => {
  await browser.setWindowSize(860, 800);
  await searchFor(browser, 'barca');
  await row(browser, 'Amarre');
  await until(browser, (now) => now.detail.includes('hace agua'), 'over the list');
  await escapeFromNowhere(browser);
  await until(browser, (now) => now.detail === '', 'closed');
}));
