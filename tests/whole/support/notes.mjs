// What the checks of Notas share: the page, its list, the note open at the right and what is said at the bottom.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { openNotebook } from './notebook.mjs';
import { eventually, page } from './ui.mjs';

export const NOTES = 'tidewater/notebook/notes';
export const noteFiles = (space) => {
  const folder = path.join(space, NOTES);
  return existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith('.md')).sort() : [];
};
export const noteText = (space, name) => readFileSync(path.join(space, NOTES, name), 'utf8');

export const openNotes = (browser) => openNotebook(browser, 'Notas');

/** The page as it stands: the list, the line over the note and what the note says. */
export const notesNow = (browser) => browser.execute(() => {
  const words = (element) => element?.innerText.replace(/\s+/g, ' ').trim() ?? '';
  const root = document.querySelector('vv-notes-page');
  if (!root) return null;
  return {
    rows: [...root.querySelectorAll('.row')].map(words),
    open: words(root.querySelector('.row[aria-current] b')),
    filters: [...root.querySelectorAll('.vv-chip')].map(words),
    head: words(root.querySelector('vv-note-view .head span')),
    actions: [...root.querySelectorAll('vv-note-view .head ki-button')].map((button) => button.textContent.trim()),
    title: root.querySelector('vv-note-view .title')?.value ?? null,
    body: words(root.querySelector('vv-note-view .body')),
    failed: words(root.querySelector('vv-note-view .failed')),
    text: words(root),
  };
});

export const seen = (browser, held, message) => eventually(() => notesNow(browser), (now) => now !== null && held(now), { message });

/** Presses a button of the page by its words: the list's, the note's or a question's. */
export const press = (browser, label, scope = 'vv-notes-page') => eventually(() => browser.execute((label, scope) => {
  const button = [...document.querySelectorAll(`${scope} button, ${scope} ki-button`)].find((one) => one.textContent.trim() === label);
  button?.click();
  return Boolean(button);
}, label, scope), Boolean, { message: `«${label}»` });

/** Opens the note of the list whose line says this. */
export const openRowOf = (browser, title) => eventually(() => browser.execute((title) => {
  const row = [...document.querySelectorAll('vv-notes-page .row')].find((one) => one.querySelector('b').textContent.trim() === title);
  row?.click();
  return row?.getAttribute('aria-current') === 'true';
}, title), Boolean, { message: `the note «${title}» open` });

/** The caret at the end of the text of the note at this place among its editors. */
export const caretInNote = (browser, at = 0) => eventually(() => browser.execute((at) => {
  const field = document.querySelectorAll('vv-note-view vv-note-text .ProseMirror')[at];
  if (!field) return false;
  field.focus();
  const range = document.createRange();
  range.selectNodeContents(field.lastElementChild);
  range.collapse(false);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
  return document.activeElement === field;
}, at), Boolean, { message: 'the caret in the note' });

/** Puts words where the caret is, one character at a time, as the keys do. */
export async function writeNote(browser, words) {
  for (const letter of words) await page(browser, 'insert', letter);
}

/** What the editors of the open note show, as markup: headings and bold are elements, never signs. */
export const noteMarkup = (browser) => browser.execute(() => [...document.querySelectorAll('vv-note-view vv-note-text .ProseMirror')].map((field) => field.innerHTML).join('\n'));

export const chooseInTalk = (browser, label) => press(browser, label, 'vv-note-view');
