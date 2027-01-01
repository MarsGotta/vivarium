// What every popover, segment, list of choices and menu does with the keyboard and with a press outside it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { HEADER_DATE, openPart } from '../support/appearance.mjs';
import { inDiscoveries, press, root, story, until, WORK as DISCOVERED, write } from '../support/discoveries.mjs';
import { inGuide, openMonths } from '../support/months.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DAY, NOW, enterDay, makeStateSpace, pressState } from '../support/publication.mjs';
import { bytes, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { launchVoice, makeVoiceSpace, openVoice, pressIn } from '../support/voice.mjs';

async function onPart(t, options = {}) {
  const space = makeStateSpace(options);
  t.after(() => removeSpace(space));
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: NOW } });
  t.after(() => app.close());
  await openPart(app.browser);
  return { space, browser: app.browser };
}

/** A press as the pointer makes one, on the first element the selector finds. */
const pressOn = (browser, selector) => browser.execute((selector) => {
  const at = document.querySelector(selector);
  const how = { bubbles: true, composed: true, cancelable: true };
  at.dispatchEvent(new PointerEvent('pointerdown', how));
  at.dispatchEvent(new PointerEvent('pointerup', how));
  at.click();
}, selector);

/** A key on whatever has the keyboard, through open shadow roots. */
const key = (browser, name) => browser.execute((name) => {
  let at = document.activeElement;
  while (at?.shadowRoot?.activeElement) at = at.shadowRoot.activeElement;
  at.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, composed: true, cancelable: true }));
}, name);

/** The words of what has the keyboard: a control inside a component speaks with its component's words. */
const focused = (browser) => browser.execute(() => {
  let at = document.activeElement;
  while (at?.shadowRoot?.activeElement) at = at.shadowRoot.activeElement;
  const words = (node) => node?.textContent.replace(/\s+/g, ' ').trim();
  return words(at) || words(at?.getRootNode().host) || at?.getAttribute('aria-label') || '';
});

const focus = (browser, selector) => browser.execute((selector) => {
  const at = document.querySelector(selector);
  (at.shadowRoot?.querySelector('button') ?? at).focus();
}, selector);

const count = (browser, selector) => browser.execute((selector) => document.querySelectorAll(selector).length, selector);

const popovers = (browser) => browser.execute(() => [...document.querySelectorAll('vv-part-meta [role="dialog"]')].map((dialog) => dialog.getAttribute('aria-label')));
const open = (browser, names) => eventually(() => popovers(browser), (found) => found.join() === names.join(), { message: `the popovers: ${names.join() || 'none'}` });

const PROSE = 'main .ProseMirror p';

test('a press on the text puts the date popover away, and drops what was not saved', async (t) => {
  const { space, browser } = await onPart(t);
  const before = bytes(space, PART_2);
  await pressOn(browser, 'vv-planned-date button');
  await open(browser, ['Entrega prevista']);
  await enterDay(browser, DAY);
  await pressOn(browser, PROSE);
  await open(browser, []);
  await pressOn(browser, 'vv-planned-date button');
  await open(browser, ['Entrega prevista']);
  assert.notEqual(await browser.execute(() => document.querySelector('vv-part-meta input[type="date"]').value), DAY);
  // The control that opened it still puts it away.
  await pressOn(browser, 'vv-planned-date button');
  await open(browser, []);
  assert.deepEqual(bytes(space, PART_2), before);
});

test('one popover of the header at a time, and a press outside closes each of the three', async (t) => {
  const { browser } = await onPart(t, { part2: { status: 'approved' } });
  await pressOn(browser, 'vv-planned-date button');
  await open(browser, ['Entrega prevista']);
  await pressOn(browser, 'vv-point-of-view button');
  await open(browser, ['Punto de vista']);
  await pressOn(browser, PROSE);
  await open(browser, []);
  await pressState(browser, 'Poner fecha…');
  await eventually(() => popovers(browser), (found) => found.length === 1, { message: 'the state popover' });
  await pressOn(browser, PROSE);
  await open(browser, []);
  assert.equal(await page(browser, 'find', HEADER_DATE, 'editor').then((found) => found.length), 0);
});

const panelRadios = 'vv-who-knows aside [role="radio"]';
const stops = (browser) => count(browser, 'vv-who-knows aside [role="radio"][tabindex="-1"]')
  .then(async (skipped) => await count(browser, panelRadios) - skipped);

const twoSecrets = (space) => {
  story(space);
  write(space, `${DISCOVERED}/roots/secrets/boat.md`, root('Secret', 'La barca', '      - { who: reader, value: not-yet }\n'));
};

test('the choices of «Quién lo sabe» are one stop, and the arrows move among them without placing anything', () => inDiscoveries(async (browser) => {
  await press(browser, 'vv-who-knows [data-group="undecided"] button.row', 'La llave');
  await eventually(() => count(browser, panelRadios), (found) => found > 2, { message: 'the choices' });
  assert.equal(await stops(browser), 1);
  await focus(browser, panelRadios);
  const first = await focused(browser);
  await key(browser, 'ArrowDown');
  const second = await focused(browser);
  assert.notEqual(second, first);
  await key(browser, 'ArrowUp');
  assert.equal(await focused(browser), first);
  await key(browser, 'ArrowUp');
  assert.notEqual(await focused(browser), first, 'it goes round');
  assert.equal(await count(browser, 'vv-who-knows aside'), 1, 'nothing was chosen, so the panel stays');
  assert.equal(await count(browser, `${panelRadios}[aria-checked="true"]`), 0);
}, twoSecrets));

test('in «Añadir» the arrows choose what is found out', () => inDiscoveries(async (browser) => {
  await eventually(() => count(browser, 'vv-who-knows aside'), (found) => found === 1, { message: 'the panel the view opens on' });
  await press(browser, 'vv-who-knows main ki-button', 'Añadir');
  await eventually(() => count(browser, panelRadios), (found) => found === 2, { message: 'the two secrets' });
  assert.equal(await stops(browser), 1);
  await focus(browser, panelRadios);
  const first = await focused(browser);
  await key(browser, 'ArrowDown');
  assert.notEqual(await focused(browser), first);
  await eventually(() => browser.execute(() => document.querySelector('vv-who-knows aside [role="radio"][aria-checked="true"]')?.textContent.trim()),
    (checked) => Boolean(checked) && !first.startsWith(checked), { message: 'the second is chosen' });
}, twoSecrets));

/** Walks the menu that has just opened: it holds the keyboard, and the arrows go round its entries. */
async function walks(browser, menu) {
  await eventually(() => browser.execute((menu) => Boolean(document.querySelector(menu)?.contains(document.activeElement)), menu), Boolean, { message: 'the menu takes the keyboard' });
  const first = await focused(browser);
  await key(browser, 'ArrowDown');
  assert.notEqual(await focused(browser), first);
  await key(browser, 'ArrowUp');
  assert.equal(await focused(browser), first);
  await key(browser, 'ArrowUp');
  const last = await focused(browser);
  assert.notEqual(last, first);
  await key(browser, 'Home');
  assert.equal(await focused(browser), first);
  await key(browser, 'End');
  assert.equal(await focused(browser), last);
  await key(browser, 'ArrowDown');
  assert.equal(await focused(browser), first);
}

const closed = (browser, menu) => eventually(() => count(browser, menu), (found) => found === 0, { message: 'the menu closes' });

test('the menu of a moment and the one of its panel take the keyboard, and Escape gives it back', () => inDiscoveries(async (browser) => {
  const row = 'vv-who-knows [data-group="undecided"] button.row';
  const rightClick = () => browser.execute((row) => document.querySelector(row).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 200 })), row);
  await until(() => browser.execute(() => document.querySelector('vv-who-knows main').innerText), 'La llave');
  await rightClick();
  await walks(browser, 'vv-discovery-menu [role="menu"]');
  await key(browser, 'Escape');
  await closed(browser, 'vv-discovery-menu [role="menu"]');
  assert.equal(await browser.execute((row) => document.activeElement === document.querySelector(row), row), true);
  await rightClick();
  await eventually(() => count(browser, 'vv-discovery-menu [role="menu"]'), (found) => found === 1, { message: 'the menu again' });
  await pressOn(browser, 'vv-who-knows main h1');
  await closed(browser, 'vv-discovery-menu [role="menu"]');

  await press(browser, row, 'La llave');
  await press(browser, 'vv-who-knows aside button.turn');
  const turns = 'vv-who-knows aside [role="menu"]';
  await walks(browser, turns);
  await key(browser, 'Escape');
  await closed(browser, turns);
  assert.equal(await focused(browser), await browser.execute(() => document.querySelector('vv-who-knows aside button.turn').textContent.trim()));
  await press(browser, 'vv-who-knows aside button.turn');
  await eventually(() => count(browser, turns), (found) => found === 1, { message: 'the menu of the panel' });
  await pressOn(browser, 'vv-who-knows aside h2');
  await closed(browser, turns);
}));

test('the menus of Raíces go round, and Escape gives the keyboard back to what opened them', async (t) => {
  const { browser } = await onPart(t);
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => count(browser, '.root-add'), (found) => found === 1, { message: 'the «+» of Raíces' });
  await pressOn(browser, '.root-add');
  await walks(browser, '.root-menu');
  await key(browser, 'Escape');
  await closed(browser, '.root-menu');
  assert.equal(await browser.execute(() => Boolean(document.activeElement.closest('.root-add'))), true);
});

/** The segments of a control and which of them is chosen, however it is drawn. */
const segments = (browser, control) => browser.execute((control) => [...document.querySelectorAll(`${control} button, ${control} ki-segment`)].map((one) => {
  const button = one.shadowRoot?.querySelector('button') ?? one;
  return { words: one.textContent.trim(), chosen: ['aria-checked', 'aria-pressed', 'aria-selected'].some((state) => button.getAttribute(state) === 'true') };
}), control);
const chosen = (browser, control) => segments(browser, control).then((all) => all.filter((one) => one.chosen).map((one) => one.words).join());

/** The accessible name of the group a control is. */
const groupName = (browser, control) => browser.execute((control) => {
  const at = document.querySelector(control);
  const group = at.querySelector('ki-segmented-control') ?? at;
  return group.getAttribute('aria-label') ?? group.shadowRoot?.querySelector('[role="radiogroup"]')?.getAttribute('aria-label') ?? null;
}, control);

test('the arrows choose among the segments of the lateral', async (t) => {
  const { browser } = await onPart(t);
  const modes = 'nav[aria-label="Navegador del árbol"] .vv-seg';
  await eventually(() => chosen(browser, modes), (words) => words === 'Ramas', { message: 'the branches' });
  await browser.execute((modes) => {
    const at = document.querySelector(`${modes} button, ${modes} ki-segment`);
    (at.shadowRoot?.querySelector('button') ?? at).focus();
  }, modes);
  await key(browser, 'ArrowRight');
  await eventually(() => chosen(browser, modes), (words) => words === 'Raíces', { message: 'the roots' });
  await key(browser, 'ArrowLeft');
  await eventually(() => chosen(browser, modes), (words) => words === 'Ramas', { message: 'back' });
});

test('the tabs of the panel are one stop, and the arrows choose among them', async (t) => {
  const { browser } = await onPart(t);
  const tabs = 'aside[aria-label="Panel"] [role="tab"]';
  await focus(browser, tabs);
  assert.equal(await focused(browser), 'Chat');
  assert.equal(await count(browser, `${tabs}[tabindex="-1"]`), await count(browser, tabs) - 1, 'one stop');
  await key(browser, 'ArrowRight');
  await eventually(() => count(browser, `${tabs}[aria-selected="true"]:nth-of-type(1)`), (first) => first === 0, { message: 'the next tab' });
  assert.match(await focused(browser), /^Comentarios/);
});

test('the two controls of the voice and of the months have a name', async (t) => {
  const space = makeVoiceSpace({});
  t.after(() => removeSpace(space));
  const app = await launchVoice(space, {});
  t.after(() => app.close());
  await openVoice(app.browser);
  await pressIn(app.browser, 'Editar la voz actual');
  await eventually(() => count(app.browser, 'vv-voice-editor nav .vv-seg'), (found) => found === 1, { message: 'the two voices' });
  assert.ok(await groupName(app.browser, 'vv-voice-editor nav .vv-seg'));
  await inGuide(async (browser) => {
    await openMonths(browser);
    assert.ok(await groupName(browser, 'vv-timeline-months .order'));
  });
});
