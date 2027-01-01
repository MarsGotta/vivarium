// What the document-views checks (docview-1 to docview-5, and the design check) share: a prepared work whose Semilla is
// written in the shapes the Vista recognises, in invented text, and the page helpers that read the Vista the author sees.
//
// The page helpers are sent to the app, or to a rendered artboard, as plain source like ui.mjs's: they count only what is
// on screen.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { makeSpace } from './space.mjs';
import { commitAt } from './resume.mjs';
import { eventually, finishAnimations } from './ui.mjs';

export const WORK = 'tidewater';
export const ZEED_FILE = `${WORK}/zeed.md`;

/** The proposal's paragraph, as the file writes it, and as «Decidir» leaves it on 19 December 2026. */
export const PROPOSAL = '**Iris Calloway, más cerca del faro (propuesta).** Que sea Iris Calloway quien le lleve a Nora la última carta.';
export const PROPOSAL_DECIDED = '**Iris Calloway, más cerca del faro (decidido el 19 de diciembre de 2026).** Que sea Iris Calloway quien le lleve a Nora la última carta.';
/** A decision whose paragraph the author edits in place. */
export const DECISION = '**Solo lo que dicen las cartas (decidido).** Lo demás lo cuenta el farero.';
/** A paragraph the Vista does not recognise: it stays under «Sin clasificar». */
export const NOTE = 'Aquí queda lo que se decidió de la temporada, en el orden en que se decidió.';

export const SEED = [
  '---',
  'type: Zeed',
  '---',
  '',
  '# Temporada 1: lo que has decidido',
  '',
  NOTE,
  '',
  '**Título decidido: *Mareas de tinta*.** Nora guarda unas cartas que nadie debería leer, e Iris Calloway quiere leerlas y no se atreve. Los capítulos van en el manuscrito.',
  '',
  '**La pregunta de la temporada.** ¿Leerá Iris Calloway las cartas? Se contesta en el episodio 9 · La última marea.',
  '',
  '## Las dos',
  '',
  '**Nora.** La que guarda. Quiere que nadie lea las cartas. Le cuesta mentir a quien quiere.',
  '',
  '**Iris Calloway.** La que pregunta. Quiere leerlas antes de que se pierdan. Teme lo que digan de su padre.',
  '',
  '## Lo que has decidido',
  '',
  DECISION,
  '',
  '**El faro marca el reloj (decidido el 3 de octubre).** Cada capítulo se cierra cuando el faro se enciende. Lo que se guarda para el final es que Iris Calloway queme las cartas delante de Nora.',
  '',
  '**La duda de Iris (decidido por Mar el 9 de octubre de 2026 tras hablarlo).** Al principio guarda cada carta que encuentra.',
  '',
  PROPOSAL,
  '',
  '| Hilo | Estado |',
  '| --- | --- |',
  '| Nora | Decidido |',
  '',
].join('\n');

/** Gives a branch of the space a point of view: the root its front matter names as who tells it. */
function tellsIt(space, branch, root) {
  const file = path.join(space, WORK, 'branches', branch);
  const source = readFileSync(file, 'utf8');
  writeFileSync(file, source.replace(/\n---\n/, `\nx-vivarium-point-of-view: "/roots/characters/${root}.md"\n---\n`));
}

/**
 * A space whose work holds the roots of Tidewater, this Semilla, the Tono and the Escaleta, committed so it is clean. Iris
 * tells chapter 5 and Nora its second part, so the two have the first two thread tones, Iris first.
 */
export function seededSpace(when = new Date(2026, 9, 3, 10, 0, 0)) {
  const space = makeSpace({ additions: [['roots', `${WORK}/roots`]] });
  tellsIt(space, 'ep3-harvest-festival/ch-05-iris/branch.md', 'iris-calloway');
  tellsIt(space, 'ep3-harvest-festival/ch-05-iris/part-2.md', 'nora-vance');
  writeFileSync(path.join(space, ZEED_FILE), SEED);
  writeFileSync(path.join(space, WORK, 'tone.md'), '---\ntype: Tone\n---\n\n**Con Nora.** Frases cortas. Nada de adverbios en -mente.\n');
  writeFileSync(path.join(space, WORK, 'outline.md'), '---\ntype: Outline\n---\n\nCapítulo 6: Iris sube al faro.\n');
  commitAt(space, 'Semilla de la temporada', when);
  return space;
}

/** Reads the Vista and the editor of the open document, as the author sees them. */
export function viewHelpers() {
  const norm = (s) => String(s ?? '').replace(/\s+/g, ' ').trim();
  const shown = (el) => {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = a.parentElement || (a.getRootNode && a.getRootNode().host)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden' || Number(cs.opacity) === 0) return false;
    }
    return true;
  };
  const text = (el) => (el ? norm(el.innerText ?? el.textContent) : null);
  const view = () => [...document.querySelectorAll('vv-doc-zeed-view, vv-doc-tone-view, vv-doc-outline-view, vv-doc-where-view, vv-doc-guide-view')].find(shown) || null;
  const cardOf = (title) => {
    const root = view();
    if (!root) throw new Error('no Vista on screen');
    const cards = [...root.querySelectorAll('.ds-card, .ds-pj, .ds-q, .ds-log, .note, .card')].filter(shown);
    const card = cards.find((c) => {
      const head = c.querySelector('h3');
      return (head && norm(head.textContent) === title) || norm(c.textContent).includes(title);
    });
    if (!card) throw new Error(`no card of the Vista reads "${title}"`);
    return card;
  };
  const toggle = () => {
    const seg = [...document.querySelectorAll('vv-view-toggle .vv-seg')].find(shown);
    if (!seg) return null;
    return Object.fromEntries([...seg.querySelectorAll('ki-segment')].map((b) => [norm(b.textContent), b.classList.contains('chosen')]));
  };
  const proseShown = () => [...document.querySelectorAll('.prose-host')].some((host) => shown(host) && host.querySelector('[contenteditable="true"]'));
  return {
    read() {
      const root = view();
      const zeed = root && root.localName === 'vv-doc-zeed-view' ? root : null;
      return {
        view: root ? root.localName : null,
        toggle: toggle(),
        proseShown: proseShown(),
        bar: zeed ? text(zeed.querySelector('.bar')) : null,
        season: zeed ? norm(zeed.querySelector('.season')?.textContent) : null,
        title: zeed ? text(zeed.querySelector('.ds-hero h1')) : null,
        premise: zeed ? text(zeed.querySelector('.ds-log')) : null,
        mentions: zeed ? [...zeed.querySelectorAll('.ds-log .vv-mention')].map(text) : [],
        question: zeed ? text(zeed.querySelector('.ds-q b')) : null,
        answered: zeed ? text(zeed.querySelector('.ds-q .answered')) : null,
        sections: root ? [...root.querySelectorAll('h2.vv-doc-h2')].filter(shown).map(text) : [],
        people: zeed ? [...zeed.querySelectorAll('.ds-pj')].filter(shown).map((p) => ({ name: text(p.querySelector('h3')), thread: p.getAttribute('data-h'), terms: [...p.querySelectorAll('dt')].map(text), says: [...p.querySelectorAll('dd')].map(text) })) : [],
        cards: zeed ? [...zeed.querySelectorAll('.ds-card')].filter(shown).map((c) => ({
          title: text(c.querySelector('h3')),
          body: text(c.querySelector('p')),
          kind: c.hasAttribute('data-prop') ? 'proposed' : c.hasAttribute('data-end') ? 'end' : 'decided',
          foot: text(c.querySelector('footer')),
        })) : [],
        leads: zeed ? [...zeed.querySelectorAll('.leads .vv-chip')].filter(shown).map(text) : [],
        swap: zeed ? text([...zeed.querySelectorAll('.ds-swap')].find(shown) || null) : null,
        watches: zeed ? text([...zeed.querySelectorAll('.leads .watches')].find(shown) || null) : null,
        notes: root ? [...root.querySelectorAll('vv-doc-notes .note')].filter(shown).map(text) : [],
        editing: [...document.querySelectorAll('.vv-in-place-editor [contenteditable="true"]')].filter(shown).map(text),
        asking: root ? text([...root.querySelectorAll('[role="alertdialog"]')].find(shown) || null) : null,
        mainWords: norm(document.querySelector('main')?.innerText),
        // The Preparar card of a part (P5), which a document of the work never shows: not «Preparar para la vista» (P19).
        prepareCard: [...document.querySelectorAll('vv-prepare-bar')].some(shown),
      };
    },
    // A press on the card that reads `title`, as the author opens its paragraph in place.
    pressCard(title) {
      const card = cardOf(title);
      card.scrollIntoView({ block: 'center' });
      const r = card.getBoundingClientRect();
      const at = { bubbles: true, cancelable: true, composed: true, clientX: r.left + 12, clientY: r.top + 12, button: 0, view: window, detail: 1 };
      const pointer = { ...at, pointerId: 1, pointerType: 'mouse', isPrimary: true };
      card.dispatchEvent(new PointerEvent('pointerdown', pointer));
      card.dispatchEvent(new PointerEvent('pointerup', pointer));
      card.dispatchEvent(new MouseEvent('click', at));
      return true;
    },
    // Presses the button that reads `label` on the card that reads `title`.
    pressOnCard(title, label) {
      const card = cardOf(title);
      const button = [...card.querySelectorAll('ki-button, button')].find((b) => shown(b) && norm(b.textContent) === label);
      if (!button) throw new Error(`the card "${title}" has no button "${label}"`);
      button.click();
      return true;
    },
    // A click somewhere outside the paragraph edited in place: on the Vista's line at its top.
    clickOutside() {
      const root = view();
      const target = (root && root.querySelector('.bar, vv-doc-cards, vv-doc-notes')) || document.querySelector('main');
      const r = target.getBoundingClientRect();
      const at = { bubbles: true, cancelable: true, composed: true, clientX: r.left + 4, clientY: r.top + 4, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, view: window };
      target.dispatchEvent(new PointerEvent('pointerdown', at));
      target.dispatchEvent(new PointerEvent('pointerup', at));
      return true;
    },
    // Puts the caret at the end of the paragraph edited in place.
    caretAtEndOfInPlace() {
      const editor = [...document.querySelectorAll('.vv-in-place-editor [contenteditable="true"]')].find(shown);
      if (!editor) throw new Error('no paragraph is open in place');
      editor.focus();
      const range = document.createRange();
      range.selectNodeContents(editor.lastElementChild || editor);
      range.collapse(false);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      return true;
    },
    // A key in the paragraph edited in place: 'Enter' ends it, 'Escape' leaves it as it was.
    pressInPlace(key, held = {}) {
      const editor = [...document.querySelectorAll('.vv-in-place-editor [contenteditable="true"]')].find(shown);
      if (!editor) throw new Error('no paragraph is open in place');
      editor.dispatchEvent(new KeyboardEvent('keydown', { key, code: key, bubbles: true, cancelable: true, composed: true, ...held }));
      return true;
    },
  };
}

const SOURCE = `(${viewHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** Runs one of the Vista's page helpers in the app. */
export const inView = (browser, name, ...args) => browser.execute(`${FINISH} const V = ${SOURCE}; return V[${JSON.stringify(name)}].apply(null, arguments);`, ...args);

/**
 * Presses «Texto» on the document open in the centre (a document of the work, or the practice guide): since P19 they open in
 * their Vista, and a check that reads or types in their text asks for the text first, as the author does.
 */
export async function showText(browser) {
  const pressed = () => browser.execute(() => {
    const toggles = [...document.querySelectorAll('vv-view-toggle')].filter((el) => el.getClientRects().length);
    const segment = toggles.map((toggle) => [...toggle.querySelectorAll('ki-segment')].find((b) => b.textContent.trim() === 'Texto')).find(Boolean);
    if (!segment) return false;
    if (!segment.classList.contains('chosen')) segment.shadowRoot.querySelector('button').click();
    return segment.classList.contains('chosen');
  });
  await eventually(pressed, Boolean, { timeout: 15_000, message: 'the document showing its text after «Texto»' });
}
