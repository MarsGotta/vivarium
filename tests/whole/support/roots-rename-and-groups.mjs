import path from 'node:path';
import { appendFileSync, writeFileSync } from 'node:fs';
import { launchApp } from './app.mjs';
import { fakeClaude } from './claude-review.mjs';
import { PART_2 } from './paths.mjs';
import { ROOTS, editInput, openRoot, unfoldRootTypes } from './roots.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const ROSE = `${ROOTS}/characters/rose.md`;
export const THEO = `${ROOTS}/characters/theo.md`;
export const GROUP = `${ROOTS}/characters/high-school`;
export const INBOUND = `${ROOTS}/relationships/nora-iris.md`;
export const ROSE_SOURCE = '---\r\ntype: Character\r\ntitle: "Rose" # author note\r\nstatus: stable\r\nx-vivarium-alias: [Clara]\r\nx-other: "kept"\r\n---\r\n\r\nNo. Rose guardó la carta.';
const THEO_SOURCE = [
  '---', 'type: Character', 'title: Theo', 'status: draft', 'sources:',
  '  - resource: all interviews from June',
  '  - resource: ../../branches/ep3-harvest-festival/ch-05-iris/part-1.md # keep the source note',
  '---', '', 'Theo guardó el papel. [Nora](./nora-vance.md "El nombre") e [Iris][iris].', '',
  '[iris]: ./iris-calloway.md', '',
].join('\n');
export const OCCURRENCES = '\n\nRose cerró la puerta. —¿Has visto a **Rose**? Rosewood es otra cosa.\n\nRose y Rose volvieron.\n\n- Rose, ven aquí.\n\nUn aviso para Rose.  \nOtra línea.\n\nTheo abrió la puerta.';
export { PART_2 };

export async function inRenameSpace(run, appearance = 'light', prepare = () => {}) {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const fake = fakeClaude({ state: 'signedOut' });
  let app;
  const start = async () => {
    app = await launchApp(space, { appearance, env: { ...fake.env, VIVARIUM_DEBUG_VERSION_PAUSE_MS: '1500' } });
    await openWork(app.browser);
    await page(app.browser, 'click', 'Raíces', 'navigator');
    await eventually(() => app.browser.execute(() => document.querySelectorAll('nav .group-toggle').length), (types) => types > 0);
    // The lateral opens with the people and their ties only, two roots in each type (S37): the checks here reach every root.
    await unfoldRootTypes(app.browser);
    await eventually(() => page(app.browser, 'find', 'Theo', 'navigator'), (hits) => hits.length > 0);
    return app.browser;
  };
  try {
    writeFileSync(path.join(space, ROSE), ROSE_SOURCE);
    writeFileSync(path.join(space, THEO), THEO_SOURCE);
    appendFileSync(path.join(space, PART_2), OCCURRENCES);
    appendFileSync(path.join(space, INBOUND), '\n\n[Theo](../characters/theo.md) y [Rose](../characters/rose.md).\n');
    prepare(space);
    git(space, 'add', '-A');
    git(space, 'commit', '-qm', 'Prepare former names and inbound links');
    await run(await start(), space, async () => {
      await app.close();
      return start();
    });
  } finally {
    try {
      await app?.close();
    } finally {
      fake.close();
      removeSpace(space);
    }
  }
}

export async function openRename(browser) {
  if ((await page(browser, 'editor'))?.title !== 'Rose') await openRoot(browser, 'Rose');
  await browser.execute(() => {
    const row = [...document.querySelectorAll('.root-row')].find((item) => item.textContent.trim() === 'Rose');
    row.dispatchEvent(new KeyboardEvent('keydown', { key: 'F10', shiftKey: true, bubbles: true }));
  });
  await page(browser, 'click', 'Renombrar…', 'navigator');
  await eventually(() => page(browser, 'find', 'Nuevo nombre', 'dialog'), (hits) => hits.length > 0);
}

export async function confirmName(browser, label) {
  await eventually(() => browser.execute((label) => {
    const control = document.querySelector(`dialog[aria-label="${label}"] ki-button[variant="primary"]`);
    return control?.shadowRoot?.querySelector('button')?.disabled === false;
  }, label), Boolean, { message: `the ${label} dialog to enable confirmation` });
  await page(browser, 'click', label, 'dialog');
}

export async function renameRose(browser) {
  await openRename(browser);
  await editInput(browser, 'ki-input[label="Nuevo nombre"]', 'Clara Whitfield');
  await confirmName(browser, 'Renombrar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Clara Whitfield');
}

export async function startGroup(browser) {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  await page(browser, 'click', 'Nuevo grupo', 'navigator');
  await browser.execute(() => {
    const menu = document.querySelector('[role="menu"][aria-label="Nuevo grupo"]');
    [...menu.querySelectorAll('button')].find((item) => item.textContent.trim() === 'Personajes').click();
  });
  await eventually(() => page(browser, 'find', 'Nombre del grupo', 'navigator'), (hits) => hits.length > 0);
}

export async function createGroup(browser, name) {
  await startGroup(browser);
  await editInput(browser, 'input[aria-label="Nombre del grupo"]', name, true);
  await eventually(() => page(browser, 'shownText', 'navigator'), (text) => text.includes(name));
}

export async function dragRoot(browser, name, group, { drop = true } = {}) {
  await unfoldRootTypes(browser);
  await browser.execute((name, group, drop) => {
    const row = [...document.querySelectorAll('.root-row')].find((item) => item.textContent.trim() === name);
    const target = [...document.querySelectorAll('vv-root-folder')].find((item) => item.getAttribute('aria-label') === group);
    const dataTransfer = new DataTransfer();
    const events = [[row.querySelector('.vv-grip'), 'dragstart'], [target, 'dragover']];
    if (drop) events.push([target, 'drop']);
    for (const [element, type] of events) {
      element.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer }));
    }
  }, name, group, drop);
  if (!drop) return;
  await eventually(() => browser.execute((name, group) => {
    const target = [...document.querySelectorAll('vv-root-folder')].find((item) => item.getAttribute('aria-label') === group);
    return [...(target?.querySelectorAll('.root-row') ?? [])].some((row) => row.textContent.trim() === name);
  }, name, group), Boolean, { message: `${name} in ${group}` });
}
