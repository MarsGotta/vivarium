import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { PART_2 } from './paths.mjs';
import { bytes } from './space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from './ui.mjs';

export const FRIDAY = '2031-12-12';
export const HEADER_DATE = 'Prevista: vie 12 dic';
export const LIBRARY_DATE = 'Próxima entrega prevista: viernes 12 de diciembre';
export const SETTINGS_FILE = '.vivarium/space.json';
export const THEMES = ['Claro', 'Oscuro', 'Como el sistema'];

export function withSeededDate(original, date) {
  return Buffer.from(original.toString().replace(/\r?\n---(?=\r?\n)/, (closing) =>
    closing.slice(0, -3) + `x-vivarium-planned: "${date}"` + closing));
}

export function seedDate(space, date = FRIDAY, file = PART_2) {
  writeFileSync(path.join(space, file), withSeededDate(bytes(space, file), date));
}

export async function openPart(browser) {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
}

export async function openSettings(browser, ready = 'Como el sistema') {
  await page(browser, 'click', 'Ajustes', 'library');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', ready), (hits) => hits.length > 0);
}

export async function waitForAppearance(browser, appearance) {
  await eventually(() => browser.execute(() => document.documentElement.classList.contains('vv-dark')),
    (dark) => dark === (appearance === 'dark'), { message: `the ${appearance} appearance` });
}
