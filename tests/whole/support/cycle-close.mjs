import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { makePublishSpace, markedBytes, openDialogFromTitleBar, openPart2, pressConfirm, WORK } from './publish.mjs';
import { CLOSE_PART_2, iso, NOW, OLDER_TEXT, WHERE, whereWeAreFile } from './resume.mjs';
import { PART_2 } from './paths.mjs';
import { bytes, git, removeSpace, snapshot, splitBranch, text } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const ROOT = 'roots/characters/iris.md';
export const FACT = 'Se fija en el cordel del abrigo; lo deja estar.';
export const SECTION = '## Hechos\n\nIris guardó el farol.';
export const ROOT_FILE = `${WORK}/${ROOT}`;
export const CLOSE_FILE = `${WORK}/.vivarium/close/${PART_2.slice(WORK.length + 1)}.json`;
export const TITLE = 'Cerrar el ciclo';
export const PUBLISH_LINE = 'Se abre el cierre de ciclo para dejar escrito lo que cambió.';
export const UNAVAILABLE = 'Claude Code no está disponible. La parte (II) ya está publicada; puedes cerrar el ciclo más tarde desde «Más acciones del ciclo».';
export const FINISH = `Terminar y guardar «${CLOSE_PART_2}»`;
export const pending = (space) => existsSync(path.join(space, CLOSE_FILE)) ? JSON.parse(text(space, CLOSE_FILE)).proposals : [];
export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));
export const closeWords = (browser) => waitForText(browser, TITLE);
/** The author gives a task to Codex, as «Qué modelo hace cada tarea» keeps it. */
export function giveToCodex(space, task) {
  const file = path.join(space, '.vivarium/agent/settings.json');
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `${JSON.stringify({ models: { [task]: { model: 'codex' } }, version: 1 })}\n`);
}
export async function ready(browser) {
  await waitForText(browser, '0 de 2 aceptadas');
  await waitForText(browser, 'Claude · listo');
}

export async function withClose(options, run) {
  const { prepublished, state, review = 'close', appearance, branchBody, env = {}, prepare } = options;
  const space = makePublishSpace();
  const claude = fakeClaude({ state, review });
  let app;
  const start = () => launchApp(space, { appearance, env: { ...claude.env, ...env, VIVARIUM_DEBUG_NOW: iso(NOW) } });
  try {
    mkdirSync(path.dirname(path.join(space, ROOT_FILE)), { recursive: true });
    writeFileSync(path.join(space, ROOT_FILE), `---\ntype: Character\ntitle: Iris\n---\n\n# Iris\n\n${SECTION}\n\n## Notas\n\nSin cambios.\n`);
    writeFileSync(path.join(space, WHERE), whereWeAreFile(OLDER_TEXT));
    if (branchBody !== undefined) {
      const { bom, frontMatter } = splitBranch(bytes(space, PART_2));
      writeFileSync(path.join(space, PART_2), Buffer.concat([bom, Buffer.from(`${frontMatter}\n${branchBody}`)]));
    }
    prepare?.(space, claude);
    if (prepublished) writeFileSync(path.join(space, PART_2), markedBytes(bytes(space, PART_2), '2026-12-09'));
    git(space, 'config', 'user.name', 'Lía Montero');
    git(space, 'config', 'user.email', 'lia@example.invalid');
    git(space, 'add', '-A');
    git(space, 'commit', '-qm', 'Prepare close');
    app = await start();
    const restart = async ({ crashed = false, resume = false, quit = false } = {}) => {
      if (quit) await app.quit();
      else if (!crashed) await app.close();
      app = await start();
      if (!resume) await openPart2(app.browser);
      return app.browser;
    };
    await openPart2(app.browser);
    await run({ app, browser: app.browser, space, claude, restart });
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

export async function publish(browser) {
  await openDialogFromTitleBar(browser);
  await pressConfirm(browser);
  await closeWords(browser);
}

export async function reopen(browser) {
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  await page(browser, 'click', 'Cerrar ciclo…', 'titleBar');
  await closeWords(browser);
}

export function action(browser, name, target) {
  return browser.execute((label, card) => {
    const proposal = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes(card));
    const button = [...(proposal?.querySelectorAll('ki-button') ?? [])].find((item) => item.textContent.trim() === label);
    if (!button) throw new Error(`Missing ${label} for ${card}`);
    button.shadowRoot.querySelector('button').click();
  }, name, target);
}

export const accept = (browser, target) => action(browser, 'Aceptar', target);
export async function finish(browser) {
  await waitForText(browser, FINISH);
  return page(browser, 'click', FINISH);
}
export const later = (browser) => page(browser, 'click', 'Ahora no');
export const waitForExit = (browser) => eventually(
  () => browser.execute(() => document.querySelector('vv-cycle-close') === null),
  Boolean, { message: 'the close leaving the screen' },
);

/**
 * What the root looks like once the author accepted a proposal on it: the same text with the day they confirmed it written
 * in its header (owner decision of 2026-12-11, R6), read from the file because the day is the app's clock.
 */
export function confirmed(expected, actual) {
  const day = /verified: \{ by: "human:author", at: "(\d{4}-\d{2}-\d{2})" \}/.exec(actual)?.[1];
  return expected.replace('title: Iris\n---', `title: Iris\nverified: { by: "human:author", at: "${day}" }\n---`);
}
