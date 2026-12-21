// What the Tono's and the practice guide's checks share (tone-view-*, guide-view-* and their design checks): a prepared
// space whose work's Tono, practice guide and practice log are written in the shapes their views recognise, in invented
// text, and the page helpers that read the two views as the author sees them.
//
// The page helpers are sent to the app, or to a rendered artboard, as plain source like ui.mjs's: they count only what is
// on screen.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import { makeSpace } from './space.mjs';
import { commitAt } from './resume.mjs';
import { finishAnimations } from './ui.mjs';

export const WORK = 'tidewater';
export const TONE_FILE = `${WORK}/tone.md`;
export const GUIDE_FILE = 'practice/narrative-guide.md';
export const LOG_FILE = 'practice/practice-log.md';
const PART_1 = `${WORK}/branches/ep3-harvest-festival/ch-05-iris/part-1.md`;

/** The dial the checks drag, as the file writes it. */
export const DISTANCE = '**Distancia (3 de 10).** Pegada a quien mira. Nunca sabe más que ella.';
/** The head with no example: the AI proposes one after it. */
export const NORA = '**Nora.** Va directa. El humor le sirve para no contestar.';

export const TONE = [
  '---',
  'type: Tone',
  '---',
  '',
  '# Cómo suena la obra',
  '',
  'Este documento dice cómo suena la obra, por encima de la voz y del oficio.',
  '',
  DISTANCE,
  '',
  '**Lo dicho y lo callado (8 de 10).** El conflicto va en lo que se calla.',
  '',
  '**Ritmo.** Se acelera en las tormentas y se para en los silencios.',
  '',
  '## Cómo narra cada cabeza',
  '',
  '**Iris Calloway.** Lo anota todo; la narración duda con ella. Frases largas cuando se justifica.',
  '',
  '**Ejemplo.** «Lo había leído dos veces. Eso no lo hacía cierto.»',
  '',
  NORA,
  '',
  '**Sí**',
  '',
  '- Detalles concretos del puerto',
  '- Cortar justo después de lo que cambia',
  '',
  '**Nunca**',
  '',
  '- Comillas rectas en los diálogos',
  '- Escenas de secundarios a solas',
  '',
].join('\n');

/** What is practised now, as the file writes it: «Dar por asentado» moves these three paragraphs. */
export const PRACTISED = [
  '**Subtexto en el diálogo (desde el 24 de noviembre).** Que no digan lo que sienten.',
  '',
  '**Así no.** —Estoy molesta porque llegaste tarde.',
  '',
  '**Así sí.** —¿Qué tal la travesía? —Larga. Como siempre.',
  '',
  '',
].join('\n');

export const GUIDE = [
  '---',
  'type: Practice',
  '---',
  '',
  '# Guía de práctica',
  '',
  '## Ahora',
  '',
  `${PRACTISED}**Cerrar antes (desde el 2 de diciembre).** Cortar la parte justo después de lo que cambia.`,
  '',
  '«Se lee como una carta que nadie mandó.» — Una lectora, sobre 2 (I), el 26 de noviembre.',
  '',
  '## Antes de publicar, mírate esto',
  '',
  '- [x] ¿Algún diálogo dice lo que ya muestra la escena? Comprobar lo marca en amarillo.',
  '- [ ] ¿La parte acaba en lo que cambia?',
  '- [ ] Léela en voz alta una vez. Escuchar la lee por ti.',
  '',
  '## Lo que ya tienes',
  '',
  '**Una sola cabeza por parte (asentado del 2 de octubre al 20 de noviembre).** Sin avisos en las últimas partes.',
  '',
  '**Menos adverbios en -mente (asentado del 3 de agosto al 15 de septiembre).**',
  '',
  'Una nota suelta de la guía.',
  '',
].join('\n');

export const LOG = [
  '---',
  'type: Practice',
  'x-vivarium-practice: log',
  '---',
  '',
  '# Bitácora de práctica',
  '',
  '## 2026-12-11',
  '',
  'Subtexto en el diálogo: dos escenas.',
  '',
  '## 2026-12-04',
  '',
  'Cerrar antes.',
  '',
  '## 2026-12-01',
  '',
  'Subtexto en el diálogo, sin borrador.',
  '',
  '## 2026-11-25',
  '',
  'Otra cosa.',
  '',
].join('\n');

/** Gives a branch of the space a point of view: the root its front matter names as who tells it. */
function tellsIt(space, branch, root) {
  const file = path.join(space, WORK, 'branches', branch);
  const source = readFileSync(file, 'utf8');
  writeFileSync(file, source.replace(/\n---\n/, `\nx-vivarium-point-of-view: "/roots/characters/${root}.md"\n---\n`));
}

/**
 * A space whose work holds the roots of Tidewater, this Tono and a part with one pair of straight quotes, and whose author
 * space holds this guide and this log, committed so it is clean. Iris tells chapter 5 and Nora its second part, so the
 * two have the first two thread tones, Iris first.
 */
export function toneGuideSpace(when = new Date(2026, 9, 4, 10, 0, 0)) {
  const space = makeSpace({ additions: [['roots', `${WORK}/roots`]] });
  tellsIt(space, 'ep3-harvest-festival/ch-05-iris/branch.md', 'iris-calloway');
  tellsIt(space, 'ep3-harvest-festival/ch-05-iris/part-2.md', 'nora-vance');
  writeFileSync(path.join(space, TONE_FILE), TONE);
  const part = readFileSync(path.join(space, PART_1), 'utf8');
  writeFileSync(path.join(space, PART_1), `${part.trimEnd()}\n\nDijo "basta" y se fue.\n`);
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, GUIDE_FILE), GUIDE);
  writeFileSync(path.join(space, LOG_FILE), LOG);
  commitAt(space, 'Tono y guía', when);
  return space;
}

/** Reads the Tono's and the guide's Vista, and acts on them as the author does. */
export function toneGuideHelpers() {
  const norm = (s) => String(s ?? '').replace(/\s+/g, ' ').trim();
  const shown = (el) => {
    if (!el || !el.isConnected || !el.getClientRects().length) return false;
    for (let a = el; a; a = a.parentElement || (a.getRootNode && a.getRootNode().host)) {
      const cs = getComputedStyle(a);
      if (cs.display === 'none' || cs.visibility === 'hidden') return false;
    }
    return true;
  };
  const text = (el) => (el ? norm(el.innerText ?? el.textContent) : null);
  // An eyebrow is drawn in capitals: its words are read as written.
  const words = (el) => (el ? norm(el.textContent) : null);
  const root = (tag) => [...document.querySelectorAll(tag)].find(shown) || null;
  const visible = (scope, selector) => [...scope.querySelectorAll(selector)].filter(shown);
  const dialOf = (name) => {
    const tone = root('vv-doc-tone-view');
    const dial = tone && visible(tone, '.dn-dial').find((d) => text(d.querySelector('h3')) === name);
    if (!dial) throw new Error(`no dial "${name}"`);
    return dial;
  };
  const headOf = (name) => {
    const tone = root('vv-doc-tone-view');
    const head = tone && visible(tone, '.dn-head').find((h) => text(h.querySelector('h3'))?.endsWith(name));
    if (!head) throw new Error(`no head "${name}"`);
    return head;
  };
  const click = (button) => {
    const inner = button.shadowRoot?.querySelector('button') ?? button;
    if (inner.disabled) return false;
    inner.click();
    return true;
  };
  const pointer = (target, type, x, y) => target.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, button: 0, buttons: type === 'pointerup' ? 0 : 1, pointerId: 7, pointerType: 'mouse', isPrimary: true, view: window }));
  return {
    tone() {
      const tone = root('vv-doc-tone-view');
      if (!tone) return null;
      return {
        bar: text(tone.querySelector('.bar')),
        title: text(tone.querySelector('h1')),
        titleItalic: text(tone.querySelector('h1 i')),
        sections: visible(tone, 'h2.vv-doc-h2').map(text),
        layers: visible(tone, '.dn-layer').map((layer) => ({ name: text(layer.querySelector('b')), line: text(layer.querySelector('div span')), current: layer.hasAttribute('data-cur'), link: layer.localName === 'button' })),
        dials: visible(tone, '.dn-dial').map((dial) => {
          const track = dial.querySelector('.dn-track');
          return {
            name: text(dial.querySelector('h3')),
            value: track.getAttribute('aria-valuenow'),
            thumb: Boolean(track.querySelector('i')),
            ends: [...dial.querySelectorAll('.dn-ends span')].map(text),
            says: text(dial.querySelector(':scope p, .vv-in-place-content > p')),
            add: visible(dial, 'ki-button').map(text).includes('Añadir'),
          };
        }),
        heads: visible(tone, '.dn-head').map((head) => ({
          initials: text(head.querySelector('.vv-ini')),
          name: text(head.querySelector('h3'))?.replace(text(head.querySelector('.vv-ini')) ?? '', '').trim(),
          thread: head.getAttribute('data-h'),
          lines: [...head.querySelectorAll('li')].map(text),
          example: text(head.querySelector('.dn-ej:not([data-prop])')),
          proposed: text(head.querySelector('.dn-ej[data-prop]')),
          buttons: visible(head, 'ki-button').map(text),
          meta: visible(head, '.vv-meta').map(text),
        })),
        yes: visible(tone, '.dn-list').length ? [...visible(tone, '.dn-list')[0].querySelectorAll('li')].map(text) : [],
        never: visible(tone, '.dn-list').length > 1 ? [...visible(tone, '.dn-list')[1].querySelectorAll('li')].map((li) => ({ rule: norm(li.firstChild?.textContent), count: text(li.querySelector('span')) })) : [],
        notes: visible(tone, 'vv-doc-notes .note').map(text),
      };
    },
    guide() {
      const guide = root('vv-doc-guide-view');
      if (!guide) return null;
      const focus = guide.querySelector('.dg-focus');
      return {
        bar: text(guide.querySelector('.bar')),
        title: text(guide.querySelector('h1')),
        eyebrow: words(focus?.querySelector('.vv-eyebrow')),
        practised: text(focus?.querySelector('h2')),
        sentence: text(focus?.querySelector('p')),
        examples: [...(focus?.querySelectorAll('.dg-ex > div') ?? [])].map(text),
        squares: [...(focus?.querySelectorAll('.dg-sq i') ?? [])].map((i) => i.hasAttribute('data-on')),
        worked: text(focus?.querySelector('.dg-trace > span:not(.trace-end)')),
        settle: visible(focus ?? guide, 'ki-button').map(text),
        asking: text(focus?.querySelector('[role="alertdialog"]')),
        also: visible(guide, '.dg-second').map((box) => ({ eyebrow: words(box.querySelector('.vv-eyebrow')), title: text(box.querySelector('h3')), worked: text(box.querySelector('.dg-trace span')) })),
        quote: text(guide.querySelector('.dg-quote .dg-q')),
        who: text(guide.querySelector('.dg-quote .who')),
        checklist: visible(guide, '.dg-check li').map((li) => ({ text: text(li.querySelector('div')), checked: li.querySelector('input').checked })),
        history: visible(guide, '.dg-hist li').map((li) => ({ title: norm(li.querySelector('i + div')?.firstChild?.textContent), state: text(li.querySelector('small')), when: text(li.querySelector('.vv-meta')), done: li.querySelector('i').hasAttribute('data-done') })),
        notes: visible(guide, 'vv-doc-notes .note').map(text),
        sections: visible(guide, 'h2.vv-doc-h2').map(text),
      };
    },
    /** The list before publishing in the Revisar dialog. */
    review() {
      const dialog = [...document.querySelectorAll('vv-review-dialog')].find((el) => el.querySelector('ki-dialog')) || null;
      const section = dialog?.querySelector('section.before');
      if (!section) return null;
      return {
        heading: text(section.querySelector('h3')),
        items: [...section.querySelectorAll('vv-guide-checklist li')].map((li) => ({ text: text(li.querySelector('div')), checked: li.querySelector('input').checked })),
      };
    },
    /** Ticks or unticks the item `at` of the list before publishing, in the guide's Vista or in Revisar. */
    tick(where, at) {
      const scope = where === 'review' ? document.querySelector('vv-review-dialog section.before') : root('vv-doc-guide-view');
      const input = scope?.querySelectorAll('vv-guide-checklist input')[at];
      if (!input) throw new Error(`no item ${at} in the list`);
      input.click();
      return true;
    },
    /** Drags a dial's thumb to `share` of its track (0 to 1), as the author does with the pointer. */
    dragDial(name, share) {
      const track = dialOf(name).querySelector('.dn-track');
      const r = track.getBoundingClientRect();
      const y = r.top + r.height / 2;
      pointer(track, 'pointerdown', r.left + r.width * 0.1, y);
      pointer(track, 'pointermove', r.left + r.width * (share / 2), y);
      pointer(track, 'pointerup', r.left + r.width * share, y);
      return true;
    },
    /** Presses a button that reads `label` on the dial `name`. */
    pressOnDial(name, label) {
      const button = visible(dialOf(name), 'ki-button').find((b) => text(b) === label);
      if (!button) throw new Error(`the dial "${name}" has no "${label}"`);
      return click(button);
    },
    /** Presses a button that reads `label` on the head `name`. */
    pressOnHead(name, label) {
      const button = visible(headOf(name), 'ki-button').find((b) => text(b) === label);
      if (!button) throw new Error(`the head "${name}" has no "${label}"`);
      return click(button);
    },
    /** Presses a button of the guide's Vista that reads `label`. */
    pressInGuide(label) {
      const guide = root('vv-doc-guide-view');
      const button = guide && visible(guide, 'ki-button').find((b) => text(b) === label);
      if (!button) throw new Error(`the guide has no "${label}"`);
      return click(button);
    },
  };
}

const SOURCE = `(${toneGuideHelpers.toString()})()`;
const FINISH = `(${finishAnimations.toString()})();`;

/** Runs one of the page helpers in the app. */
export const inToneGuide = (browser, name, ...args) => browser.execute(`${FINISH} const V = ${SOURCE}; return V[${JSON.stringify(name)}].apply(null, arguments);`, ...args);
