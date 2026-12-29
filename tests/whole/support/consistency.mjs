import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude } from './claude-review.mjs';
import { makeNormSpace, openPart2 } from './norm.mjs';
import { CHAPTER_5, PART_2 } from './paths.mjs';
import { git, removeSpace } from './space.mjs';
import { waitForLibrary } from './ui.mjs';
import { openConnectionsScreen } from './settings.mjs';

const BIBLE = {
  root: 'roots/characters/daniel.md', name: 'Daniel', type: 'Character',
  quote: 'semanas', text: 'Daniel creyó durante semanas que era culpa suya.',
  evidence: 'Daniel creyó durante horas que era culpa suya.',
  rationale: 'Daniel solo se creyó culpable durante horas.',
};
const KNOWLEDGE = {
  root: 'roots/secrets/plan.md', name: 'El plan de Nora', type: 'Secret',
  quote: 'desvió a Margot', text: 'Theo desvió a Margot para proteger el plan de Nora.',
  evidence: 'x-vivarium-known-by:\n  - who: ../characters/theo.md\n    since: ../../branches/ep3-harvest-festival/ch-05-iris/part-3.md',
  // What the team reads of it at part 2: as the page of the root says it, never with a key of the file.
  told: 'Theo (roots/characters/theo.md): ',
  rationale: 'Theo conoce El plan de Nora antes de que se lo cuenten.',
};

export async function withConsistency(options, run) {
  const { appearance, codex = 'connected', claude = 'connected', failure, hold = false, kind = 'bible' } = options;
  const seed = readFileSync(new URL('../../../fixtures/norm-check/part-2.md', import.meta.url), 'utf8');
  const space = makeNormSpace();
  const part = path.join(space, PART_2);
  const story = kind === 'bible' ? BIBLE : KNOWLEDGE;
  const root = path.join(space, 'tidewater', story.root);
  const published = `${CHAPTER_5}/part-1.md`.slice('tidewater/'.length);
  writeFileSync(part, `${seed}\n\n${story.text}\n`);
  mkdirSync(path.dirname(root), { recursive: true });
  const header = `---\ntype: ${story.type}\ntitle: ${story.name}\n`;
  writeFileSync(root, kind === 'bible' ? `${header}---\n\n${story.evidence}\n` : `${header}${story.evidence}\n---\n`);
  if (kind === 'knowledge') {
    const theo = path.join(space, 'tidewater/roots/characters/theo.md');
    mkdirSync(path.dirname(theo), { recursive: true });
    writeFileSync(theo, '---\ntype: Character\ntitle: Theo\n---\n');
    writeFileSync(path.join(space, CHAPTER_5, 'part-3.md'),
      '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 3\n---\n\nNora le contó el plan a Theo.\n');
  }
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Seed consistency evidence');
  const fake = fakeClaude();
  const folder = path.dirname(fake.env.SHELL);
  const config = { codex, claude, failure, hold, part, published, ...story };
  writeFileSync(path.join(folder, 'consistency.json'), JSON.stringify(config));
  const script = readFileSync(new URL('./fake-consistency.mjs', import.meta.url), 'utf8');
  for (const agent of ['codex', 'claude']) {
    writeFileSync(path.join(folder, agent), `#!${process.execPath}\n${script}`, { mode: 0o700 });
  }
  let app;
  try {
    app = await launchApp(space, { appearance, env: fake.env });
    await waitForLibrary(app.browser);
    await run(app.browser, {
      space, part, story, saw: (name) => existsSync(path.join(folder, name)),
      read: (name) => readFileSync(path.join(folder, name), 'utf8'),
      /** Whether an agent left a file whose name starts like this: «claude-craft» for Claude's «Escritura». */
      ran: (prefix) => readdirSync(folder).some((name) => name.startsWith(prefix)),
      release: () => writeFileSync(path.join(folder, 'release'), ''),
      // The app closed and opened again on the same space, with the same agents.
      async restart() {
        await app.close();
        app = await launchApp(space, { appearance, env: fake.env });
        await waitForLibrary(app.browser);
        return app.browser;
      },
    });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

export async function openConnections(browser) {
  await openConnectionsScreen(browser);
}

export { openPart2 };
