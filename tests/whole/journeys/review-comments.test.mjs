import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, git, removeSpace, splitBranch, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import {
  commentHighlights, DECISIONS, LEAVES, makeReviewSpace, NORM, openComments, RATIONALE,
  reviewComment, seedComments, VOICE,
} from '../support/review-comments.mjs';

const leaves = (space) => JSON.parse(text(space, LEAVES)).comments;
const decisions = (space) => text(space, DECISIONS).trim().split('\n').map((line) => JSON.parse(line));
const panel = (browser) => page(browser, 'shownText', 'panel');
const click = async (browser, label) => {
  await eventually(() => page(browser, 'find', label, 'panel'), (matches) => matches.length > 0,
    { message: `"${label}" in the Comments tab` });
  return page(browser, 'click', label, 'panel');
};
const until = (read, ready, message) => eventually(read, ready, { message });
const prose = (space) => splitBranch(bytes(space, PART_2)).body;
const card = (browser, rationale = RATIONALE) =>
  until(() => panel(browser), (words) => words?.includes(rationale), 'the comment card');

async function visit(space, use) {
  const app = await launchApp(space);
  try {
    await openComments(app.browser);
    await use(app.browser);
  } finally {
    await app.close();
  }
}

function journey(name, run) {
  test(name, async () => {
    const space = makeReviewSpace();
    try {
      await run(space);
    } finally {
      removeSpace(space);
    }
  });
}

journey('comments-1 · open cards and highlights follow the prose order', async (space) => {
  const norm = reviewComment(prose(space), NORM, { label: 'norma', rationale: 'Otra palabra.', proposal: 'pena' });
  seedComments(space, [norm, reviewComment(prose(space), VOICE)]);
  await visit(space, async (browser) => {
    const words = await card(browser, norm.rationale);
    // Since 24 December 2026 the badge names the reading; what the comment is finely about follows it («voz»).
    assert.ok(words.includes('Escritura') && words.includes('voz') && words.includes('Corrección') && words.includes('pena'), words);
    assert.ok(words.indexOf(RATIONALE) < words.indexOf(norm.rationale));
    assert.deepEqual(await commentHighlights(browser), [VOICE, NORM]);
  });
});

journey('comments-2 · accepting a proposal changes only its bytes and is one undo', async (space) => {
  const original = bytes(space, PART_2);
  const comment = reviewComment(prose(space), VOICE);
  seedComments(space, [comment]);
  await visit(space, async (browser) => {
    await card(browser);
    await click(browser, 'Aceptar');
    const proposed = Buffer.from(original.toString().replace(VOICE, comment.proposal));
    await until(() => bytes(space, PART_2), (saved) => saved.equals(proposed), 'the exact accepted replacement');
    await until(() => leaves(space)[0].status, (status) => status === 'accepted', 'the accepted status');
    assert.ok(decisions(space).some((entry) => entry.kind === 'acceptComment' && entry.commentId === comment.id &&
      entry.quote === VOICE && entry.proposal === comment.proposal &&
      entry.proposedBy === 'ai' && entry.decidedBy === 'author'));
    await page(browser, 'shortcut', 'z');
    await until(() => bytes(space, PART_2), (saved) => saved.equals(original), 'one undo restoring the original bytes');
  });
});

journey('comments-3 · rejection records style without touching the prose', async (space) => {
  const original = bytes(space, PART_2);
  const comment = reviewComment(prose(space), VOICE);
  seedComments(space, [comment]);
  await visit(space, async (browser) => {
    await card(browser);
    await click(browser, 'Rechazar');
    await until(() => page(browser, 'find', 'Es un error', 'panel'), (matches) => matches.length > 0, 'the Error choice');
    assert.ok((await page(browser, 'find', 'Sin motivo', 'panel')).length > 0);
    await click(browser, 'Es mi estilo');
    await until(() => leaves(space)[0].status, (status) => status === 'rejected', 'the rejected status');
    assert.equal(leaves(space)[0].reason, 'estilo');
    assert.ok(decisions(space).some((entry) => entry.kind === 'rejectComment' &&
      entry.commentId === comment.id && entry.reason === 'estilo'));
    assert.deepEqual(bytes(space, PART_2), original);
  });
});

journey('comments-4 · a note is kept on the author’s selection', async (space) => {
  const note = 'Revisar el ritmo mañana.';
  await visit(space, async (browser) => {
    assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
    await until(() => page(browser, 'find', 'Comentar', 'editor'), (matches) => matches.length > 0, 'Comentar on the selection');
    await page(browser, 'click', 'Comentar', 'editor');
    const measure = await browser.$('textarea[aria-label="Comentario tuyo"]');
    await measure.setValue(note);
    await page(browser, 'click', 'Solo para mí', 'editor');
    await card(browser, note);
    assert.deepEqual(await commentHighlights(browser), ['quedo']);
    const [saved] = leaves(space);
    assert.equal(saved.author, 'author');
    assert.equal(saved.quote, 'quedo');
    assert.equal(saved.rationale, note);
    assert.match(saved.id, /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    assert.match(git(space, 'ls-files', '--others', '--exclude-standard', '--', LEAVES), /part-2\.md\.json/);
  });
});

journey('comments-5 · deleting the anchored occurrence never moves the comment to its repeat', async (space) => {
  const quote = '—Me quedo.';
  writeFileSync(path.join(space, PART_2), `${text(space, PART_2)}\nElla recordó sus palabras: ${quote}\n`);
  seedComments(space, [reviewComment(prose(space), quote)]);
  const detached = async (browser) => {
    await click(browser, '1 comentario suelto: su fragmento ya no está');
    const words = await card(browser);
    assert.ok(words.includes(`Citaba: «${quote}»`));
    assert.deepEqual(await commentHighlights(browser), []);
  };
  await visit(space, async (browser) => {
    await card(browser);
    assert.deepEqual(await commentHighlights(browser), [quote]);
    assert.equal(await page(browser, 'selectWord', 2, quote), true);
    await browser.keys('Backspace');
    await until(() => prose(space), (body) => body.indexOf(quote) === body.lastIndexOf(quote) && body.includes(quote), 'only the other occurrence on disk');
    await detached(browser);
  });
  await visit(space, detached);
});

journey('comments-6 · closing and reopening preserves an anchored comment', async (space) => {
  seedComments(space, [reviewComment(prose(space), VOICE)]);
  for (let launch = 0; launch < 2; launch++) {
    await visit(space, async (browser) => {
      await card(browser);
      assert.deepEqual(await commentHighlights(browser), [VOICE]);
    });
  }
});

// comments-7: use the store's work lock to put the outside edit between the click and the read.
async function whileReviewWaits(space, write) {
  const lock = spawn('python3', ['-c', [
    'import fcntl, os, sys',
    'work = os.open(sys.argv[1], os.O_RDONLY)',
    'fcntl.flock(work, fcntl.LOCK_EX)',
    'print("locked", flush=True)',
    'sys.stdin.read()',
  ].join('\n'), path.join(space, 'tidewater')], { stdio: ['pipe', 'pipe', 'inherit'] });
  const exited = once(lock, 'exit');
  try {
    const ready = once(lock.stdout, 'data').then(([data]) => String(data).trim());
    assert.equal(await Promise.race([ready, exited.then(() => null)]), 'locked');
    await write();
  } finally {
    lock.stdin.end();
    await exited;
  }
}

journey('comments-7 · an outside edit makes acceptance stale and preserves the current bytes', async (space) => {
  seedComments(space, [reviewComment(prose(space), VOICE)]);
  await visit(space, async (browser) => {
    await card(browser);
    const changed = text(space, PART_2).replace(VOICE, ', como lo hacía su padre,');
    await whileReviewWaits(space, async () => {
      await click(browser, 'Aceptar');
      await until(() => browser.execute('return document.querySelector(".ProseMirror").contentEditable'),
        (editable) => editable === 'false', 'the editor held by the acceptance');
      writeFileSync(path.join(space, PART_2), changed);
    });
    await until(() => page(browser, 'find', '1 comentario suelto: su fragmento ya no está', 'panel'),
      (matches) => matches.length > 0, 'the detached section after the outside edit');
    await until(() => panel(browser), (words) => words?.includes('El fragmento ha cambiado'), 'the stale proposal message');
    assert.equal(leaves(space)[0].status, 'open');
    assert.equal(text(space, PART_2), changed);
  });
});

journey('comments-8 · review shows its working controls and keeps disconnected features hidden', async (space) => {
  seedComments(space, [reviewComment(prose(space), VOICE)]);
  await visit(space, async (browser) => {
    await card(browser);
    for (const action of ['Aceptar', 'Rechazar']) {
      assert.ok((await page(browser, 'find', action, 'panel')).length > 0, action);
    }
    // Since 24 December 2026 «Revisar» also checks without AI, so it stays available when disconnected (review-8 had it disabled).
    assert.equal(await browser.execute(() => document.querySelector('vv-cycle-actions ki-button').disabled), false);
    for (const action of ['Responder', 'Ir a la raíz', 'Enviar a la IA']) {
      assert.deepEqual(await page(browser, 'find', action, null), [], action);
    }
  });
});

journey('comments-edges · undoing the acceptance of a whole-paragraph proposal keeps the comment of the paragraph next to it', async (space) => {
  const original = bytes(space, PART_2);
  const body = prose(space);
  const whole = '—No hace falta que te quedes —dijo Nora.';
  const neighbour = '—Me quedo.';
  const first = reviewComment(body, whole, { proposal: '—No hace falta que te quedes —repitió Nora.', label: 'voz' });
  const second = reviewComment(body, neighbour, { proposal: '—Me quedo, sí.', rationale: 'Otra cosa.', label: 'norma' });
  seedComments(space, [first, second]);
  await visit(space, async (browser) => {
    await card(browser);
    assert.deepEqual(await commentHighlights(browser), [whole, neighbour]);
    await click(browser, 'Aceptar');
    await until(() => bytes(space, PART_2), (saved) => !saved.equals(original), 'the accepted replacement');
    // The file is written before the editor shows what the acceptance left.
    await until(() => commentHighlights(browser), (marked) => marked.length === 1 && marked[0] === neighbour,
      'only the comment next to the replaced paragraph still marked');
    await page(browser, 'shortcut', 'z');
    await until(() => bytes(space, PART_2), (saved) => saved.equals(original), 'one undo restoring the original bytes');
    assert.ok((await commentHighlights(browser)).includes(neighbour), 'undoing the acceptance detached the comment next to it');
  });
});
