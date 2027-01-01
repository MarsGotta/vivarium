// «Buscar en toda la obra» on the Mac (P24, E85 to E97), on the built app: how she gets there, what she sees, where a result
// takes her and how she comes back. No AI is connected, and the search changes no file.
import assert from 'node:assert/strict';
import { chmodSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { PART_1, PART_2, WORK, crumbs, inSearch, key, manyParts, marked, press, row, searchFor, searchKey, shown, slowSearch, strip, until, write } from '../support/search.mjs';
import { snapshot } from '../support/space.mjs';
import { eventually, openBranch, expandAll, page } from '../support/ui.mjs';

const choose = (browser, action) => browser.executeAsync((action, done) => {
  window.__TAURI_INTERNALS__.invoke('plugin:event|emit', { event: 'app-menu', payload: action }).then(() => done(true), (error) => done(String(error)));
}, action);
const open = (browser) => until(browser, (now) => now.focused, 'the search page with the cursor in its field');
const leave = (browser, label) => press(browser, 'vv-search-strip ki-button', label);
const back = (browser) => page(browser, 'click', 'Atrás', 'titleBar');
const writing = (browser, label) => eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === label, { message: `the editor showing ${label}` });
const stripSays = (browser, words) => eventually(() => strip(browser), (text) => text.includes(words), { message: `the strip saying ${words}` });
const marks = (browser, word) => eventually(() => marked(browser), (found) => found.join() === word, { message: `«${word}» marked` });
const part = async (browser, label) => {
  await expandAll(browser);
  await openBranch(browser, label);
};
const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

test('E85 · «Buscar» in the lateral, ⇧⌘F and Edición open the page with the cursor in the field; from focus mode, Atrás goes back to it', async () => {
  await inSearch(async ({ browser }) => {
    await part(browser, 'Parte (II)');
    await press(browser, 'vv-navigator .search-row button', 'Buscar');
    await open(browser);
    assert.match(await crumbs(browser), /Tidewater \/ Buscar$/);
    await back(browser);
    await writing(browser, 'Parte (II)');

    await choose(browser, 'search');
    await open(browser);
    await write(browser, 'barca');
    await until(browser, (now) => now.rows.length > 0, 'the search starting when she stops writing');
    await back(browser);
    await writing(browser, 'Parte (II)');
    await searchKey(browser);
    const again = await open(browser);
    assert.equal(again.selected, 'barca', 'with a search made, ⇧⌘F selects its words');

    await back(browser);
    await writing(browser, 'Parte (II)');
    await press(browser, 'vv-editor-pane ki-icon-button[label="Modo foco"], header ki-icon-button[label*="foco"], vv-editor-pane [label*="foco"]').catch(() => choose(browser, 'focus'));
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.workspace.focus-mode'))), Boolean, { message: 'focus mode' });
    await searchKey(browser);
    await open(browser);
    assert.equal(await browser.execute(() => Boolean(document.querySelector('.workspace.focus-mode'))), false);
    await back(browser).catch(() => key(browser, '[', { metaKey: true }));
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.workspace.focus-mode')) && document.querySelector('.focus-title')?.textContent.trim()), (title) => title === 'Parte (II)', { message: 'the part in focus mode again' });
  });
});

test('E86 · the chat list offers the search of the whole work with the words written, and Atrás returns to the chat', async () => {
  await inSearch(async ({ browser }) => {
    await key(browser, 'J', { metaKey: true, shiftKey: true, code: 'KeyJ' });
    await eventually(() => browser.execute(() => {
      const field = document.querySelector('vv-conversation-list input');
      if (!field) return false;
      field.value = 'bicicleta';
      field.dispatchEvent(new Event('input', { bubbles: true }));
      return true;
    }), Boolean, { message: 'the search of the conversations' });
    await press(browser, 'vv-conversation-list ki-button', 'Buscar en toda la obra');
    const now = await until(browser, (page) => page.field === 'bicicleta' && page.text.includes('no sale en esta obra'), 'the words searched');
    assert.match(now.text, /«bicicleta» no sale en esta obra\./);
    await back(browser);
    await eventually(() => crumbs(browser), (text) => text.endsWith('Chat'), { message: 'back in the chat' });
  });
});

test('E87 and E88 · before writing she reads where it looks, then her last words; whole words, without accents, ñ apart', async () => {
  const files = { [PART_2]: '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\nLa canción duró dos años. La radio seguía puesta.\n' };
  await inSearch(async ({ browser }) => {
    await searchKey(browser);
    let now = await open(browser);
    assert.match(now.text, /Mira en el texto/);
    assert.doesNotMatch(now.text, /Lo último que buscaste/);
    for (const [words, expected] of [['CANCION', 1], ['anos', 0], ['radios', 0], ['la radio', 1], ['radio la', 0], ['años', 2]]) {
      await write(browser, words);
      await key(browser, 'Enter');
      now = await until(browser, (page) => page.rows.length === expected && (expected > 0 || page.text.includes(`«${words}» no sale`) || page.text.includes('no está escrita así')), `«${words}»`);
      await sleep(150);
    }
    await press(browser, 'vv-search-page ki-icon-button[label="Vaciar"]');
    now = await until(browser, (page) => page.text.includes('Lo último que buscaste'), 'the last searches');
    const recents = await browser.execute(() => [...document.querySelectorAll('vv-search-page .recent')].map((one) => one.textContent.trim()));
    assert.deepEqual(recents, ['años', 'radio la', 'la radio', 'radios', 'anos']);
    await press(browser, 'vv-search-page .recent', 'la radio');
    await until(browser, (page) => page.field === 'la radio' && page.rows.length === 1, 'a last search made again');
    await press(browser, 'vv-search-page ki-icon-button[label="Vaciar"]');
    await press(browser, 'vv-search-page ki-button', 'Olvidar');
    await until(browser, (page) => !page.text.includes('Lo último que buscaste'), 'forgotten');
  }, { files });
});

test('E89, E90 and E91 · every place at once with no AI; one place alone; a click or the arrows show a result without moving the list', async () => {
  await inSearch(async ({ browser, space }) => {
    const before = authorFiles(space);
    await searchFor(browser, 'barca');
    // Where each note of the Cuaderno stands is read after the results are on the page.
    let now = await until(browser, (page) => / · /.test(page.rows[4] ?? ''), 'where the decision stands');
    assert.deepEqual(now.chips, ['Todo · 8', 'Ramas · 2', 'Raíces · 1', 'Árbol · 1', 'Cuaderno · 3', 'Conversaciones · 1']);
    assert.equal(now.rows.length, 8);
    assert.match(now.rows[0], /^5 \(I\)/, 'a part as the boards name it');
    assert.match(now.rows[2], /Amarre de Nora ?Objeto · firme/);
    assert.match(now.rows[4], /Decisiones ?13 de diciembre · al día/);
    assert.match(now.chosen, /^5 \(I\)/, 'the first comes chosen');
    assert.match(now.detail, /Nora la esperaba en la cocina\. La barca de Theo seguía fuera\. Nadie había salido a por ella\./);
    assert.doesNotMatch(now.text, /IA/);
    assert.equal(await browser.execute(() => document.querySelectorAll('[data-result] .vv-hit').length), 8);

    const places = () => browser.execute(() => [...document.querySelectorAll('[data-result]')].map((element) => Math.round(element.getBoundingClientRect().top)));
    const still = await places();
    await row(browser, 'Amarre de Nora');
    now = await until(browser, (page) => page.detail.includes('hace agua'), 'the root at the right');
    assert.deepEqual(await places(), still, 'the list does not move');
    await key(browser, 'ArrowDown');
    now = await until(browser, (page) => page.chosen.includes('Escaleta'), 'the arrows');
    assert.match(now.detail, /Junto al faro/);
    await key(browser, 'ArrowUp');
    await until(browser, (page) => page.chosen.includes('Amarre'), 'and back');

    await press(browser, 'vv-search-page .vv-chip', 'Ramas · 2');
    now = await until(browser, (page) => page.rows.length === 2, 'only the branches');
    await write(browser, 'santo');
    await key(browser, 'Enter');
    now = await until(browser, (page) => page.text.includes('Nada en Ramas.'), 'nothing in the branches');
    await press(browser, 'vv-search-page ki-button', 'Ver el único de toda la obra');
    await until(browser, (page) => page.rows.length === 1 && page.filter === 'Todo · 1', 'all of the work');
    assert.deepEqual(authorFiles(space), before, 'searching changes no file');
  }, { env: { VIVARIUM_DEBUG_NOW: '2026-12-14T18:00:00Z' } });
});

test('E92 · each result opens at its place with the word marked, a published part to be read and the chat at its message', async () => {
  await inSearch(async ({ browser, space }) => {
    const before = authorFiles(space);
    await searchFor(browser, 'barca');
    const ways = [
      ['(I) Episodio', 'Capítulo 5 / Parte (I)', 1, () => row(browser, '(I) Episodio', 'dblclick')],
      ['(II) Episodio', 'Capítulo 5 / Parte (II)', 2, async () => { await row(browser, '(II) Episodio'); await press(browser, 'vv-search-detail ki-button', 'Abrir'); }],
      ['Amarre', 'Amarre de Nora', 3, async () => { await row(browser, 'Amarre'); await key(browser, 'Enter', { metaKey: true }); }],
      ['Escaleta', 'Escaleta', 4, () => row(browser, 'Escaleta', 'dblclick')],
      ['Decisiones', 'Cuaderno / Decisiones', 5, () => row(browser, 'Decisiones', 'dblclick')],
      ['Revisiones', 'Cuaderno / Revisiones', 6, () => row(browser, 'Revisiones', 'dblclick')],
      ['Notas', 'Cuaderno / Notas', 7, () => row(browser, 'Notas', 'dblclick')],
      ['Dudas', 'Chat', 8, () => row(browser, 'Dudas', 'dblclick')],
    ];
    for (const [name, trail, at, go] of ways) {
      await go();
      await stripSays(browser, `«barca» · ${at} de 8`);
      await marks(browser, 'barca');
      assert.ok((await crumbs(browser)).endsWith(trail), `${name}: ${await crumbs(browser)}`);
      if (name === '(I) Episodio') {
        assert.equal(await browser.execute(() => document.querySelector('.tiptap')?.getAttribute('contenteditable')), 'false', 'a published part opens to be read');
      }
      if (name === 'Decisiones') {
        assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-notebook-pane textarea'))), false, 'the decision is read, not edited');
      }
      if (name === 'Dudas') {
        const where = await browser.execute(() => CSS.highlights.get('vv-search').values().next().value.startContainer.parentElement?.closest('ki-markdown, ki-message') !== null
          || CSS.highlights.get('vv-search').values().next().value.startContainer.getRootNode() instanceof ShadowRoot);
        assert.ok(where, 'marked in the message');
      }
      await leave(browser, 'Volver a la búsqueda');
      await open(browser);
    }
    assert.deepEqual(authorFiles(space), before, 'the mark never enters the text');
  });
});

test('E92 and E102 · what was said in a conversation kept as a note opens that note, marked in its message; who says it is not searched', async () => {
  const talk = '---\ntype: Note\ntitle: "La sospecha"\nx-vivarium-date: "2026-12-14"\nx-vivarium-conversation: "ya-no-esta"\n---\n\n**Tú**\n\n¿Y si Theo lo oye?\n\n**Claude**\n\nTendría que callarse el astillero.\n';
  await inSearch(async ({ browser, space }) => {
    const before = authorFiles(space);
    await searchFor(browser, 'astillero');
    await until(browser, (now) => now.rows.length === 1, 'the one note');
    await row(browser, 'Notas', 'dblclick');
    await marks(browser, 'astillero');
    const where = await browser.execute(() => {
      const [range] = CSS.highlights.get('vv-search');
      const note = range.startContainer.parentElement?.closest('vv-note-view');
      return { open: note?.querySelector('.title')?.value ?? '', message: range.startContainer.parentElement?.closest('vv-note-text')?.innerText.trim() ?? '' };
    });
    assert.deepEqual(where, { open: 'La sospecha', message: 'Tendría que callarse el astillero.' });
    await leave(browser, 'Volver a la búsqueda');
    await open(browser);
    await write(browser, 'Claude');
    await key(browser, 'Enter');
    await until(browser, (now) => now.rows.length === 0 && now.text.includes('Claude'), 'nobody said it');
    assert.deepEqual(authorFiles(space), before);
  }, { files: { 'tidewater/notebook/notes/la-sospecha.md': talk } });
});

test('E92 · an old note about who knows what opens Quién sabe qué, where those notes are, with the one found marked', async () => {
  const old = (title, body) => `---\ntype: Knowledge\ntitle: ${title}\nx-vivarium-date: "2026-12-02"\nx-vivarium-who: Iris\n---\n\n${body}\n`;
  await inSearch(async ({ browser, space }) => {
    const before = authorFiles(space);
    for (const [words, found, file] of [['astillero', 'Iris no sabe de la carta', 'iris-carta'], ['molino', 'Iris no sabe de la carta', 'iris-otra-carta'], ['gaviota', 'gaviota', 'iris-gaviota']]) {
      await searchFor(browser, words);
      await until(browser, (now) => now.rows.length === 1, `the one note with «${words}»`);
      await browser.execute(() => document.querySelector('vv-search-page [data-ordinal]')?.scrollIntoView());
      await key(browser, 'ArrowDown');
      await key(browser, 'Enter', { metaKey: true });
      await stripSays(browser, `«${words}» · 1 de 1`);
      await marks(browser, found);
      const at = await browser.execute(() => [...CSS.highlights.get('vv-search')][0].startContainer.parentElement?.closest('vv-who-knows .note-list li')?.dataset.entry ?? '');
      assert.ok(at.includes(file), `marked in its own note, also when another has the same title: ${at}`);
      assert.match(await crumbs(browser), /Descubrimientos$/);
      await leave(browser, 'Volver a la búsqueda');
      await open(browser);
    }
    assert.deepEqual(authorFiles(space), before);
  }, { files: {
    'tidewater/notebook/knowledge/iris-carta.md': old('Iris no sabe de la carta', 'La vio Lena en el astillero.'),
    'tidewater/notebook/knowledge/iris-otra-carta.md': old('Iris no sabe de la carta', 'La escondió Theo en el molino, no en su casa.'),
    'tidewater/notebook/knowledge/iris-gaviota.md': old('Iris no vio la gaviota', 'Estaba dormida.'),
  } });
});

test('E92 · a word only a relationship says, for the second of its two, is found and marked on its page', async () => {
  const bond = '---\ntype: Relationship\ntitle: Las hermanas\nx-vivarium-properties:\n  - name: Lo que siente\n    holds: text-per-root\n    values:\n      - { of: ../characters/nora-vance.md, value: le tiene miedo }\n      - { of: ../characters/iris-calloway.md, value: la admira en secreto }\n---\n\nSin texto.\n';
  await inSearch(async ({ browser }) => {
    const found = await searchFor(browser, 'admira');
    assert.equal(found.rows.length, 1, found.rows.join(' | '));
    await row(browser, 'Las hermanas', 'dblclick');
    await stripSays(browser, '«admira» · 1 de 1');
    await marks(browser, 'admira');
  }, { files: { 'tidewater/roots/relationships/hermanas.md': bond } });
});

test('E93 · strip, ⇧⌘F and Atrás bring back words, filter, chosen result and height; Anterior and Siguiente go on; × leaves', async () => {
  const files = manyParts();
  await inSearch(async ({ browser }) => {
    await searchFor(browser, 'faro');
    await press(browser, 'vv-search-page .vv-chip', 'Ramas');
    await press(browser, 'vv-search-page [data-group]');
    await until(browser, (now) => now.rows.length === 50, 'fifty of the group');
    await row(browser, 'noche 3 del');
    await browser.execute(() => { const main = document.querySelector('vv-search-page main'); main.scrollTop = 400; main.dispatchEvent(new Event('scroll')); });
    const kept = async () => browser.execute(() => Math.round(document.querySelector('vv-search-page main').scrollTop));
    const same = async (way) => {
      const now = await until(browser, (page) => page.rows.length === 50, way);
      assert.equal(now.field, 'faro', way);
      assert.match(now.filter, /^Ramas/, way);
      assert.match(now.chosen, /noche 3 del/, way);
      await eventually(kept, (top) => top === 400, { message: `${way}: the same height` });
    };
    for (const way of ['strip', 'keys', 'back']) {
      await key(browser, 'Enter', { metaKey: true });
      await stripSays(browser, '«faro» · 3 de 62');
      if (way === 'strip') await leave(browser, 'Volver a la búsqueda');
      else if (way === 'keys') await searchKey(browser);
      else await back(browser);
      await same(way);
    }

    await key(browser, 'Enter', { metaKey: true });
    await stripSays(browser, '3 de 62');
    await leave(browser, 'Siguiente');
    await stripSays(browser, '4 de 62');
    await leave(browser, 'Anterior');
    await stripSays(browser, '3 de 62');
    await leave(browser, 'Anterior');
    await stripSays(browser, '2 de 62');
    await back(browser);
    await until(browser, (now) => now.chosen.includes('noche 2 del'), 'Atrás goes back to the search, not to each step');

    await key(browser, 'Enter', { metaKey: true });
    await stripSays(browser, '2 de 62');
    await press(browser, 'vv-search-strip ki-icon-button[label="Dejar la búsqueda"]');
    await eventually(() => strip(browser), (text) => text === '', { message: 'no strip' });
    assert.deepEqual(await marked(browser), []);
    await writing(browser, 'Parte (I)');
  }, { files });
});

test('E94 · hundreds come folded by the kit’s top level, each with its number, and «Ver más» brings the rest', async () => {
  await inSearch(async ({ browser }) => {
    await searchFor(browser, 'faro');
    let now = await shown(browser);
    assert.equal(now.rows.filter((one) => one.includes('noche')).length, 0);
    assert.deepEqual(now.groups.length, 1);
    assert.match(now.groups[0], /^\+ Episodio 3 ?62$/);
    await press(browser, 'vv-search-page .vv-chip', 'Ramas · 62');
    await until(browser, (page) => page.text.includes('Por episodios, en orden de lectura'), 'how they are ordered');
    await press(browser, 'vv-search-page [data-group]');
    now = await until(browser, (page) => page.rows.length === 50, 'fifty');
    await press(browser, 'vv-search-page ki-button', 'Ver 12 más');
    await until(browser, (page) => page.rows.length === 62 && !page.text.includes('más'), 'the rest');
    await press(browser, 'vv-search-page [data-group]');
    await until(browser, (page) => page.rows.length === 0, 'folded again');
  }, { files: manyParts() });
});

test('E95 · what the work does not say has no suggestions; a sentence not written so offers each word with its number', async () => {
  await inSearch(async ({ browser }) => {
    await searchKey(browser);
    await write(browser, 'bicicleta');
    await key(browser, 'Enter');
    let now = await until(browser, (page) => page.text.includes('no sale'), 'nothing');
    assert.match(now.text, /«bicicleta» no sale en esta obra\. Se buscan palabras enteras, tal como las escribes\./);
    assert.deepEqual(now.chips, []);
    assert.equal(now.detail, '');
    await write(browser, 'barca faro bicicleta');
    await key(browser, 'Enter');
    now = await until(browser, (page) => page.text.includes('Esa frase no está escrita así.'), 'not so written');
    assert.match(now.text, /Puedes buscar una sola palabra:/);
    await press(browser, 'vv-search-page ki-button', 'barca · 8');
    await until(browser, (page) => page.field === 'barca' && page.rows.length === 8, 'the word alone');
  });
});

test('E96 · a file that cannot be read is told, and a search that does not answer keeps the words', async () => {
  await inSearch(async ({ browser, space }) => {
    const file = path.join(space, PART_2);
    chmodSync(file, 0o000);
    try {
      await searchFor(browser, 'barca');
      let now = await until(browser, (page) => page.text.includes('No se ha podido mirar en'), 'what could not be read');
      assert.match(now.text, /No se ha podido mirar en .*\(II\)\. Lo demás está completo\./);
      assert.equal(now.rows.length, 7);
      await press(browser, 'vv-search-page ki-button', 'Ver en Salud');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('#project-health-details:popover-open'))), Boolean, { message: 'Salud' });
      await browser.execute(() => document.querySelector('#project-health-details').hidePopover());
      chmodSync(file, 0o644);
      await press(browser, 'vv-search-page ki-button', 'Volver a intentarlo');
      now = await until(browser, (page) => page.rows.length === 8, 'read again');
      assert.doesNotMatch(now.text, /No se ha podido/);
    } finally {
      chmodSync(file, 0o644);
    }

    const work = path.join(space, WORK);
    renameSync(work, `${work}-away`);
    try {
      await write(browser, 'muelle');
      await key(browser, 'Enter');
      const now = await until(browser, (page) => page.text.includes('No se ha podido buscar.'), 'no answer');
      assert.match(now.text, /Tus textos están bien\. Es la búsqueda la que no responde\./);
      assert.equal(now.field, 'muelle');
      assert.deepEqual(now.rows, []);
    } finally {
      renameSync(`${work}-away`, work);
    }
    await press(browser, 'vv-search-page ki-button', 'Volver a intentarlo');
    await until(browser, (page) => page.rows.length > 0, 'it answers again');
  });
});

test('E97 · a sentence that no longer says the word, a part that is gone, and a sentence that changed and keeps it', async () => {
  await inSearch(async ({ browser, space }) => {
    await searchFor(browser, 'barca');
    const second = path.join(space, PART_2);
    const first = path.join(space, PART_1);
    await row(browser, '(II) Episodio');
    await until(browser, (now) => now.detail.includes('quien cuenta deudas'), 'the sentence of part II');
    writeFileSync(second, readFileSync(second, 'utf8').replace('cada barca amarrada', 'cada barca vieja'));
    await until(browser, (now) => now.chosen.includes('barca vieja') && now.detail.includes('barca vieja'), 'it updates by itself');
    writeFileSync(second, readFileSync(second, 'utf8').replace('cada barca vieja', 'cada cosa'));
    let now = await until(browser, (page) => page.detail.includes('Esta frase ha cambiado'), 'it no longer says it');
    assert.match(now.detail, /\(II\) ya no dice «barca» aquí\./);
    assert.match(now.detail, /Abrir la parte/);
    rmSync(first);
    await row(browser, '(I) Episodio');
    now = await until(browser, (page) => page.detail.includes('ya no está en el árbol'), 'gone');
    assert.match(now.detail, /Se archivó o se quitó después de buscar\./);
    assert.doesNotMatch(now.detail, /Abrir/);
    await press(browser, 'vv-search-detail ki-button', 'Quitar de la lista');
    await until(browser, (page) => page.rows.length === 7, 'taken off');
    await row(browser, '(II) Episodio');
    await press(browser, 'vv-search-detail ki-button', 'Abrir la parte');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text.includes('cada cosa'), { message: 'the part that was II, open' });
  });
});

test('E91 · under 900 px the detail opens over the list on a press, and closes with × or Esc', async () => {
  await inSearch(async ({ browser }) => {
    await browser.setWindowSize(860, 800);
    await searchFor(browser, 'barca');
    assert.equal((await shown(browser)).detail, '');
    for (const way of ['cross', 'escape']) {
      await row(browser, 'Amarre');
      await until(browser, (now) => now.detail.includes('hace agua'), 'over the list');
      if (way === 'cross') await press(browser, 'vv-search-detail ki-icon-button[label="Cerrar el detalle"]');
      else await key(browser, 'Escape');
      await until(browser, (now) => now.detail === '', way);
      await sleep(100);
    }
  });
});

test('E89 · «Buscando» shows only when the search takes long, and what was found stays until the new answer comes', async () => {
  await inSearch(async ({ browser }) => {
    await searchKey(browser);
    await open(browser);
    await browser.execute(slowSearch, 1500);
    await write(browser, 'barca');
    const waiting = () => browser.execute(() => ({
      spinner: document.querySelector('vv-search-page .vv-find ki-spinner')?.label === 'Buscando',
      skeleton: document.querySelectorAll('vv-search-page .vv-sk').length,
      rows: document.querySelectorAll('vv-search-page [data-result]').length,
    }));
    await eventually(waiting, (now) => now.spinner && now.skeleton === 6, { interval: 50, message: 'the first search taking long' });
    await until(browser, (now) => now.rows.length === 8, 'its answer');
    await write(browser, 'muelle');
    await eventually(waiting, (now) => now.spinner && now.rows === 8, { interval: 50, message: 'the old results while the new ones come' });
    await until(browser, (now) => now.rows.length === 3, 'the new answer');
  });
});

test('E91 to E93 · by keyboard alone: to the search, through the results, into one and back', async () => {
  await inSearch(async ({ browser }) => {
    await searchKey(browser);
    await open(browser);
    await write(browser, 'barca');
    await key(browser, 'Enter');
    await until(browser, (now) => now.rows.length === 8, 'the results');
    await key(browser, 'ArrowDown');
    await key(browser, 'ArrowDown');
    await until(browser, (now) => now.chosen.includes('Amarre') && now.focused, 'the third chosen, the cursor still in the field');
    await key(browser, 'Enter', { metaKey: true });
    await stripSays(browser, '«barca» · 3 de 8');
    for (const label of ['Volver a la búsqueda', 'Anterior', 'Siguiente']) {
      assert.equal(await browser.execute((label) => {
        const button = [...document.querySelectorAll('vv-search-strip ki-button')].find((one) => one.textContent.trim() === label);
        button.focus();
        return document.activeElement === button;
      }, label), true, `${label} takes the keyboard`);
    }
    await searchKey(browser);
    const now = await until(browser, (page) => page.chosen.includes('Amarre'), 'back');
    assert.equal(now.selected, 'barca');
  });
});

test('E89 and E97 · in a collection of poems every name is its own: a poem, a motif, and never a part or an episode', async () => {
  const poem = 'orillas/branches/la-orilla.md';
  await inSearch(async ({ browser, space }) => {
    const found = await searchFor(browser, 'vuelve');
    assert.deepEqual(found.chips, ['Todo · 2', 'Ramas · 1', 'Raíces · 1']);
    assert.match(found.rows[0], /^La orilla borrador El agua vuelve/);
    assert.match(found.rows[1], /^El mar Motivo/);
    writeFileSync(path.join(space, poem), readFileSync(path.join(space, poem), 'utf8').replace('El agua vuelve', 'El agua llega'));
    await row(browser, 'El mar');
    await until(browser, (now) => now.detail.includes('El mar'), 'the motif at the right');
    await row(browser, 'La orilla');
    const changed = await until(browser, (now) => now.detail.includes('Esta frase ha cambiado'), 'the sentence that changed');
    assert.match(changed.detail, /La orilla ya no dice «vuelve» aquí\. Abrir el poema Quitar de la lista$/);
    assert.doesNotMatch(changed.text, /episodio|capítulo|\bpartes?\b/i);
  }, { additions: [['space-additions/orillas', 'orillas']], tree: 'Orillas' });
});

const decision = (title, date, words) => `---\ntype: Decision\ntitle: ${title}\nx-vivarium-date: "${date}"\nx-vivarium-decision: ${words}\n---\n\n${words}\n`;

test('E92, E114 · a decision too old to be listed at first, opened from a search, has its row brought into sight', async () => {
  const newer = Object.fromEntries(Array.from({ length: 24 }, (_, at) => [`${WORK}/notebook/decisions/otra-${at}.md`,
    decision(`Decisión número ${at + 1}`, `2026-11-${String(at + 1).padStart(2, '0')}`, 'El faro sigue encendido.')]));
  await inSearch(async ({ browser }) => {
    await searchFor(browser, 'zarzamora');
    await row(browser, 'Decisiones', 'dblclick');
    await eventually(() => browser.execute(() => {
      const head = document.querySelector('vv-decisions-page .head[aria-current="true"]');
      if (!head?.textContent.includes('La farola vieja')) return false;
      const box = head.getBoundingClientRect();
      return head.contains(document.elementFromPoint(box.left + 20, box.top + box.height / 2));
    }), Boolean, { message: 'the row of the decision in sight' });
  }, { files: { ...newer, [`${WORK}/notebook/decisions/farola.md`]: decision('La farola vieja', '2026-01-02', 'La zarzamora tapa la farola.') } });
});
