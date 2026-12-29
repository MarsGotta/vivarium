// gdd:roots-9
// Round 11: notes the bring-in kept in `archive/` whose type the kit has now are one proposal in Salud, brought in as roots in one step
// or declined until the archive changes. Invented notes only.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inMaps, write } from '../support/maps.mjs';
import { openHealth } from '../support/metrics.mjs';
import { eventually } from '../support/ui.mjs';

const WORK = 'tidewater';
const GROUP = `${WORK}/archive/grafo/grupos/las-gaviotas.md`;
const MOTIF = `${WORK}/archive/grafo/motivos/la-sal.md`;

const seed = (space) => {
  write(space, GROUP, 'type: Grupo\ntitle: Las gaviotas', 'Siempre llegan antes que la marea.');
  write(space, MOTIF, 'type: Motivo\ntitle: La sal', 'Vuelve en cada escena.');
};

/** Presses a button of the open health popover by its words. */
const press = (browser, label) => browser.execute((label) => {
  const button = [...document.querySelectorAll('footer [role=region] ki-button')].find((item) => item.textContent.trim() === label);
  button?.click();
  return Boolean(button);
}, label);

const region = (browser) => browser.execute(() => document.querySelector('footer [role=region]')?.innerText.replace(/\s+/g, ' ') ?? '');

test('roots-9 · the archive notes of a type the kit has are one proposal in Salud, and «Traer a Raíces» moves them with their text', () =>
  inMaps(async (browser, space) => {
    const motif = readFileSync(path.join(space, MOTIF), 'utf8');
    const said = await openHealth(browser);
    assert.match(said.replace(/\s+/g, ' '), /2 notas del archivo son colectivos o motivos\. ¿Traerlas a Raíces\?/);
    await eventually(() => press(browser, 'Ver'), Boolean, { message: 'the proposal opened' });
    const open = await eventually(() => region(browser), (now) => now.includes('Las gaviotas') && now.includes('La sal'), { message: 'the titles' });
    assert.match(open, /Traer a Raíces/);
    assert.ok(existsSync(path.join(space, GROUP)), 'nothing moves before the button');
    await eventually(() => press(browser, 'Traer a Raíces'), Boolean, { message: 'the button' });
    await eventually(() => existsSync(path.join(space, WORK, 'roots/groups/las-gaviotas.md')), Boolean, { message: 'the group a root' });
    // They go one after the other.
    await eventually(() => existsSync(path.join(space, WORK, 'roots/motifs/la-sal.md')), Boolean, { message: 'the motif a root' });
    await eventually(() => !existsSync(path.join(space, GROUP)) && !existsSync(path.join(space, MOTIF)), Boolean, { message: 'both gone from the archive' });
    const moved = readFileSync(path.join(space, WORK, 'roots/motifs/la-sal.md'), 'utf8');
    assert.equal(moved, motif.replace('type: Motivo', 'type: "Motif"'), 'only the type changes');
    assert.match(readFileSync(path.join(space, WORK, 'roots/groups/las-gaviotas.md'), 'utf8'), /Siempre llegan antes que la marea\./);
  }, undefined, seed));

test('roots-9 · «Ahora no» hides the proposal and leaves the notes in the archive', () =>
  inMaps(async (browser, space) => {
    await openHealth(browser);
    await eventually(() => press(browser, 'Ver'), Boolean, { message: 'the proposal opened' });
    await eventually(() => press(browser, 'Ahora no'), Boolean, { message: 'declined' });
    await eventually(() => region(browser), (now) => !now.includes('notas del archivo'), { message: 'the proposal gone' });
    assert.ok(existsSync(path.join(space, GROUP)) && existsSync(path.join(space, MOTIF)));
    assert.ok(existsSync(path.join(space, WORK, '.vivarium/archived-roots-dismissed.json')));
  }, undefined, seed));
