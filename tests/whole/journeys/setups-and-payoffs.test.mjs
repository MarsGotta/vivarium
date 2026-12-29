// gdd:setups-1 setups-2 setups-3 setups-4 setups-5 setups-6 setups-7 (@assumed, owner decision of 2026-12-12)
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { giveViews } from '../support/space.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { accept, publish, withClose } from '../support/cycle-close.mjs';
import { openPart2, pressReview } from '../support/publish.mjs';
import { authorFiles, inFunction, waitForStoryCards } from '../support/story-function.mjs';
import { text } from '../support/space.mjs';
import { eventually, openWork, page, openView } from '../support/ui.mjs';

const PAID = /«La carta» se cumple en Parte \(IV\), escena 2 \(La cocina\), y nada lo plantó antes\./;
const PLANTED = /«La llave» se planta en Parte \(I\), escena 1, y no ha vuelto\./;

test('setups-1, setups-2, setups-7 · Comprobar says what was paid with no setup and what was planted and never paid, and writes nothing', () =>
  inFunction(async (browser, space) => {
    const before = authorFiles(space);
    await openPart2(browser);
    await pressReview(browser);
    const cards = await waitForStoryCards(browser, ['setups']);
    const card = cards.find((item) => item.group === 'setups');
    assert.equal(card.rows, 2);
    assert.match(card.text, PAID);
    assert.match(card.text, /«Nora abrió por fin la carta y la leyó de pie, sin sentarse\.»/, 'the sentence of the scene');
    assert.match(card.text, /Plántalo antes: nómbralo en una escena anterior\./);
    assert.match(card.text, PLANTED);
    assert.match(card.text, /«Iris dejó el farol junto a la verja y guardó la llave bajo la piedra/);
    assert.match(card.text, /Decide dónde se cumple, o ciérralo o abandónalo en su raíz\./);
    assert.deepEqual(authorFiles(space), before);
  }));

// setups-3 says «When the author opens Comprobar»: the card of setups and payoffs is no longer drawn again in Métricas, where
// it repeated the card «Plantados que no han vuelto» (design review R82; it belongs to Comprobar and to the threads of Cronología).
test('setups-3 · an object that pays off in one scene is found like a thread', () =>
  inFunction(async (browser, space) => {
    mkdirSync(path.join(space, 'tidewater/roots/objects'), { recursive: true });
    writeFileSync(path.join(space, 'tidewater/roots/objects/pluma.md'), '---\ntype: Object\ntitle: La pluma\nx-vivarium-state: cumplido\n---\n\nUna pluma.\n');
    await openPart2(browser);
    await pressReview(browser);
    const cards = await waitForStoryCards(browser, ['setups']);
    assert.match(cards.find((item) => item.group === 'setups').text, /«La pluma» se cumple en Parte \(IV\), escena 1, y nada lo plantó antes\./);
  }));

test('setups-4 · Cronología marks the thread span and its card says the gap with the sentence and the place', () =>
  inFunction(async (browser, space) => {
    // E161: Cronología is offered once something has a date.
    giveViews(space);
    await openWork(browser);
    await openView(browser, 'Cronología');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-timeline .vv-thread').length), (count) => count > 0, { message: 'the thread spans' });
    const marked = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-thread')]
      .filter((thread) => thread.querySelector('ki-icon.gap')).map((thread) => thread.querySelector('button').textContent.trim().replace(/\s+/g, ' '))),
    (names) => names.length === 2, { message: 'both threads carry the gap marker' });
    assert.ok(marked.some((name) => name.startsWith('La carta')) && marked.some((name) => name.startsWith('La llave')));
    await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-thread button')].find((button) => button.textContent.includes('La carta')).click());
    const card = await eventually(() => browser.execute(() => document.querySelector('vv-timeline-thread-card')?.innerText.replace(/\s+/g, ' ')),
      Boolean, { message: 'the thread card' });
    assert.match(card, /Plantación y desenlace/);
    assert.match(card, PAID);
    assert.match(card, /«Nora abrió por fin la carta/);
  }));

test('setups-5 · the close proposes a thread with the ordinary proposal on its root, and the author decides it', () =>
  withClose({ review: 'close-thread', prepare: (space) => {
    mkdirSync(path.join(space, 'tidewater/roots/threads'), { recursive: true });
    writeFileSync(path.join(space, 'tidewater/roots/threads/carta.md'), '---\ntype: Thread\ntitle: La carta\nx-vivarium-opened: sin abrir\n---\n\nLa carta que Nora guarda.\n');
  } }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 3 aceptadas');
    await waitForText(browser, 'Nora volverá a abrir la carta antes del final del episodio.');
    await accept(browser, 'Nora volverá a abrir la carta');
    await waitForText(browser, '1 de 3 aceptadas');
    assert.match(text(space, 'tidewater/roots/threads/carta.md'), /Nora volverá a abrir la carta antes del final del episodio\./);
  }));

test('setups-6 · the agents read the setups with no arguments and are refused one', () =>
  withClose({ review: 'close-thread' }, async ({ browser, claude }) => {
    await publish(browser);
    await waitForText(browser, 'Claude · listo');
    assert.equal(claude.read('setups-refused'), 'true');
    assert.equal(JSON.parse(claude.read('setups-read')).supported, true);
  }));
