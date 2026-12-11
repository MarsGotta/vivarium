// The legacy space with a root already in the tree, and what the author reads of the decisions the plan asks for.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { legacySpace } from './bring-in.mjs';
import { git } from './space.mjs';

export const NORA = 'tidewater/roots/characters/nora-vance.md';
export const NORA_BYTES = '---\ntype: Character\ntitle: "Nora Vance"\n---\n\nLa que ya estaba en el árbol.\n';
export const DOCX = 'bible/13-chronology.docx';

/** The legacy space plus a root of the tree that the bible's profile of Nora Vance would collide with, saved in the history. */
export function spaceWithRootInTheWay() {
  const space = legacySpace();
  mkdirSync(path.dirname(path.join(space, NORA)), { recursive: true });
  writeFileSync(path.join(space, NORA), NORA_BYTES);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A root of the tree');
  return space;
}

/** The alert for the file that cannot be read, as the author reads it. */
export const unreadableAlert = (browser) => browser.execute(() => {
  const alert = document.querySelector('vv-bring-in-decisions ki-alert');
  if (!alert) return null;
  const text = (node) => node.textContent.replace(/\s+/g, ' ').trim();
  return { heading: alert.getAttribute('heading'), body: text(alert).replace(/(Archivar tal cual|Omitir)/g, '').trim(), buttons: [...alert.querySelectorAll('ki-button')].map(text) };
});

/** The sheet for a file in the way: title, body and buttons. */
export const conflictSheet = (browser) => browser.execute(() => {
  const sheet = document.querySelector('vv-bring-in-decisions .sheet');
  if (!sheet) return null;
  const text = (node) => node.textContent.replace(/\s+/g, ' ').trim();
  return {
    title: text(sheet.querySelector('.sheet-title')),
    body: text(sheet.querySelector('.sheet-body')),
    buttons: [...sheet.querySelectorAll('ki-button')].map(text),
    diff: Boolean(sheet.querySelector('ki-diff')),
  };
});
