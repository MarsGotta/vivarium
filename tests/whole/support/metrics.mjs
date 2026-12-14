import { rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fakeClaude } from './claude-review.mjs';
import { mentionSpace, openMentionApp } from './mentions.mjs';
import { installCodex } from './settings.mjs';
import { PART_2 } from './paths.mjs';
import { removeSpace, snapshot, splitBranch, text } from './space.mjs';
import { eventually, page, openView } from './ui.mjs';

export const TONE = 'tidewater/tone.md';
export const MALFORMED = 'tidewater/roots/objects/shell.md';
export const BROKEN = 'tidewater/roots/relationships/nora-iris.md';
export const TARGET = '../characters/missing.md';
export const DUPLICATE = 'tidewater/roots/characters/iris-calloway.md';

export function authorFiles(space) {
  return Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.split('/').includes('.vivarium')));
}

export async function metricsFixture(t, { appearance, problems = false, state = 'connected', codex = null } = {}) {
  const space = mentionSpace();
  let app;
  let fake;
  t.after(async () => {
    try {
      await app?.close();
    } finally {
      fake?.close();
      removeSpace(space);
    }
  });
  for (const [file, type] of [['zeed', 'Zeed'], ['tone', 'Tone'], ['outline', 'Outline'], ['where-we-are', 'State']]) {
    writeFileSync(path.join(space, 'tidewater', file + '.md'), `---\ntype: ${type}\n---\n`);
  }
  rmSync(path.join(space, 'tidewater/roots/objects/unreadable.md'));
  const early = 'tidewater/branches/ep3-harvest-festival/ch-04-low-tide/branch.md';
  writeFileSync(path.join(space, early), text(space, early) + '\nLa brújula brilló.\n');
  writeFileSync(path.join(space, 'tidewater/roots/objects/compass.md'), '---\ntype: Object\ntitle: La brújula\n---\n');
  const part = splitBranch(Buffer.from(text(space, PART_2)));
  writeFileSync(path.join(space, PART_2), part.frontMatter + '\n—Corre, corre.\n\nLa marea subió.\n');
  if (problems) {
    rmSync(path.join(space, TONE));
    writeFileSync(path.join(space, MALFORMED), '---\ntitle: La concha\n---\n');
    writeFileSync(path.join(space, BROKEN), text(space, BROKEN) + `\n[Alguien](${TARGET})\n`);
    writeFileSync(path.join(space, DUPLICATE), text(space, DUPLICATE).replace('  - La vigía', '  - La vigía\n  - NORA'));
  }
  const before = authorFiles(space);
  fake = fakeClaude({ state });
  if (codex) installCodex(fake, codex);
  app = await openMentionApp(space, { appearance, env: fake.env });
  return {
    space, fake, before, browser: app.browser,
    async rebuild(index) {
      await app.close();
      for (const suffix of ['', '-wal', '-shm', '-journal']) {
        rmSync(path.join(space, index + suffix), { force: true });
      }
      app = await openMentionApp(space, { appearance, env: fake.env });
      return app.browser;
    },
  };
}

export async function openMetrics(browser, craft = false) {
  await openView(browser, 'Métricas');
  if (craft) await page(browser, 'click', 'Oficio', null);
  const title = craft ? 'Oficio por parte' : 'Métricas de consistencia';
  return eventually(() => page(browser, 'shownText', 'editor'), (value) => value?.includes(title), { message: title });
}

export async function openHealth(browser) {
  await eventually(() => browser.execute(() => document.querySelector('footer button[aria-expanded]')?.textContent.trim()),
    (text) => text === 'Salud: revisar', { message: 'the project health dot, which shows only when something asks to be put right' });
  await browser.execute(() => document.querySelector('footer button[aria-expanded]').click());
  return eventually(() => browser.execute(() => document.querySelector('footer [role=region]')?.innerText),
    Boolean, { message: 'the project health checks' });
}
