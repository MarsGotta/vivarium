// What the author-voice checks share: an author space whose voice files hold what the drawing of
// "Tu voz" shows, the debug clock of the scenarios, and the presses the voice screen needs.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { waitForText } from './claude-review.mjs';
import { PART_2 } from './paths.mjs';
import { iso, NOW } from './resume.mjs';
import { git, makeSpace } from './space.mjs';
import { eventually, page, waitForLibrary } from './ui.mjs';

export const TODAY = '2026-12-09';
export const NARRATIVE = 'Ficción por entregas';
export const CURRENT = 'voice/current/narrative.md';
export const IDEAL = 'voice/ideal/narrative.md';
export const DISTANCE = 'voice/distance/narrative.md';
export const LOG = 'voice/log.md';
export const INDEX = 'voice/index.md';
export const PLACE = 'Ep. 3 · Cap. 5 · (II)';

export const TRAITS = [
  'Frases cortas después de un gesto; las largas, para lo que se piensa.',
  'Diálogo con raya y casi sin acotaciones.',
  'Objetos que vuelven: el fajo, la campana, el farol.',
  'Explica emociones que el gesto ya cuenta.',
];
export const DECLARED = 'Quiero que los objetos digan lo que los personajes callan, y que el final no se explique.';
export const PASSAGES = [
  'Tenía la cara de quien ha decidido algo y todavía no sabe qué.',
  'Ninguna estaba hecha para un muelle a oscuras.',
];
export const GAP = { title: 'Explicar después del gesto', before: 'con las manos hundidas en el chaquetón', cut: ', como hacía su padre,' };
export const LOG_LINES = [
  ['2026-11-14', 'Voz creada al migrar el árbol'],
  ['2026-11-21', 'Objetos que vuelven'],
  ['2026-12-02', 'Diálogo con raya, casi sin acotaciones'],
];
export const PARAGRAPH = 'El muelle olía a sal y a gasóleo frío de la noche. Iris caminaba delante, con las manos hundidas en el chaquetón, y Nora contaba las barcas amarradas como quien cuenta deudas pendientes. Del otro lado de la bocana, la luz del faro giraba despacio y dejaba sobre el agua un camino de plata que se deshacía antes de llegar a la orilla.';

const front = (role) => `---\ntype: Voice\nx-vivarium-voice: ${role}\n---\n\n# ${NARRATIVE}\n`;
const meta = (date) => `*Tidewater · ${PLACE} · ${date}*`;

/** The files of a voice that holds what the drawing shows, as the author's own Markdown. */
export const VOICE_FILES = {
  [INDEX]: '---\nokf_version: "0.3"\ntitle: Voz\ntype: Voice\n---\n',
  [CURRENT]: `${front('current')}\n${TRAITS.map((trait) => `- ${trait}\n`).join('')}`,
  [IDEAL]: `${front('ideal')}\n${DECLARED}\n\n## Esto es\n\n${PASSAGES.map((passage) => `> ${passage}\n\n${meta('2026-12-02')}\n`).join('\n')}`,
  [DISTANCE]: `${front('distance')}\n### ${GAP.title}\n\n> ${GAP.before}~~${GAP.cut}~~\n\n${meta('2026-12-02')}\n`,
  [LOG]: `---\ntype: Voice\nx-vivarium-voice: log\n---\n\n# Registro\n\n${LOG_LINES.map(([date, text]) => `- ${date} · current · ${text}\n`).join('')}`,
};

/** Writes the voice's files into the space, and whether the close may polish toward the ideal voice. */
export function writeVoice(space, { polish = true, files = VOICE_FILES } = {}) {
  for (const [name, source] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(space, name)), { recursive: true });
    writeFileSync(path.join(space, name), source);
  }
  if (polish !== undefined) {
    mkdirSync(path.join(space, '.vivarium'), { recursive: true });
    writeFileSync(path.join(space, '.vivarium/space.json'), `${JSON.stringify({ voicePolish: polish })}\n`);
  }
}

/** A prepared Tidewater space with part 2 as the publishing checks have it, a git repository with an identity. */
export function makeVoiceSpace({ voice = true, polish = true } = {}) {
  const space = makeSpace({ additions: [['mark-published/part-2.md', PART_2]], gitRepo: false });
  if (voice) writeVoice(space, { polish });
  git(space, 'init', '-q', '-b', 'main');
  git(space, 'config', 'user.name', 'Lía Montero');
  git(space, 'config', 'user.email', 'lia@example.invalid');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Prepared space');
  return space;
}

export function launchVoice(space, { appearance, env = {} } = {}) {
  return launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: iso(NOW), ...env } });
}

/** The author chooses "Tu voz" in the library and waits for the screen. */
export async function openVoice(browser) {
  await waitForLibrary(browser);
  await page(browser, 'click', 'Tu voz', 'library');
  await waitForText(browser, 'Voz actual');
}

/** Presses `label` on the `nth` control that reads it inside one of the voice's columns. */
export function press(browser, label, nth = 0) {
  return page(browser, 'click', label, null, nth);
}

/** A text of the voice, by its accessible name: «Cómo es», «Cuándo no», what the author declares. */
const field = (label) => `vv-voice vv-voice-field [contenteditable][aria-label="${label}"]`;

/** Writes `value` over what a field of the voice holds, as the author does (E77: no «Guardar», it saves by itself). */
export async function writeInField(browser, label, value) {
  await eventually(() => browser.execute((selector, text) => {
    const found = document.querySelector(selector);
    if (!found) return false;
    found.focus();
    getSelection().selectAllChildren(found);
    document.execCommand('insertText', false, text);
    return true;
  }, field(label), value), Boolean, { message: `the field «${label}»` });
}

/** Gives the open trait a name, which saves it when it had none. */
export const nameTrait = (browser, value) => browser.execute((words) => {
  const name = document.querySelector('vv-voice-trait .name');
  name.value = words;
  name.dispatchEvent(new Event('change', { bubbles: true }));
}, value);

/** What a field of the voice shows, or null while it is not there. */
export const fieldWords = (browser, label) => browser.execute((selector) => document.querySelector(selector)?.innerText.trim() ?? null, field(label));

/** Presses the control of Tu voz that says `words`, or is named so. */
export async function pressIn(browser, words, scope = 'vv-voice') {
  await eventually(() => browser.execute((within, wanted) => {
    const controls = [...document.querySelectorAll(`${within} button, ${within} ki-button, ${within} ki-icon-button, ${within} a, ${within} ki-menu-item, ${within} ki-radio, ${within} ki-segment`)];
    const found = controls.find((item) => [item.textContent, item.getAttribute('label'), item.getAttribute('aria-label')]
      .some((said) => said?.replace(/\s+/g, ' ').trim() === wanted));
    if (!found) return false;
    // A segment answers to the button inside it.
    (found.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found).click();
    return true;
  }, scope, words), Boolean, { message: `«${words}» on Tu voz` });
}

/** Leaves Tu voz, or the page of it, with Escape. */
export const escapeVoice = (browser) => browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));

export const logOf = (source) => source.split('\n').filter((line) => line.startsWith('- ')).map((line) => line.slice(2).split(' · '));

export async function untilFile(read, message) {
  return eventually(read, Boolean, { message });
}
