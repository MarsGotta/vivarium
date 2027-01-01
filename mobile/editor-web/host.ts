// The desktop's editor, run as it is, in a page the phone's WebView shows. No Angular and no Tauri: `ProseEditor` is plain
// TypeScript over TipTap. This file is the whole of what the phone adds around it: the messages of `protocol.ts`, and a
// pause that tells the screen when to save. It holds no Markdown and never parses or writes any.
import { actOnBlock, heldBlock, watchHold } from './blocks';
import { PHONE_DRAWERS } from './drawn';
import { showFound } from './found';
import { versionScreen } from './versions';
import { es } from '../../ui/src/copy/es';
import { ProseEditor } from '../../ui/src/editor/prose-editor';
import { MentionLedger } from '../../ui/src/rules/writing/mention-ledger';
import { applyText } from '../../ui/src/rules/text';
import type { PositionedParagraph } from '../../ui/src/editor/spelling-marks';
import type { NormSlip, SpellingRange } from '../../ui/src/engine/bindings';
import type { Answer, FromEditor, Question, ToEditor } from './protocol';

/** How long the author's typing rests before the blocks are sent. The desktop saves 2 seconds after the last key. */
export const PAUSE_MS = 400;

export interface EditorHost {
  receive(message: ToEditor): void;
  destroy(): void;
  /** The editor itself, for tests. */
  readonly editor: ProseEditor;
}

/** The blocks that reach past the editor are the screen's: the page is only asked for the ones it can put in by itself. */
const nothing = (): void => undefined;
const NO_HOOKS = { scene: nothing, comment: nothing, draft: nothing, ask: nothing, dictate: nothing, createRoot: nothing, connect: nothing, used: nothing };

export function createEditorHost(element: HTMLElement, post: (message: FromEditor) => void, pause = PAUSE_MS): EditorHost {
  let timer: ReturnType<typeof setTimeout> | null = null;
  /** The paragraphs the last spelling request collected, with where each sits: the answer is drawn against them. */
  const collected: Collected = { token: 0, version: 0, seen: -1, paragraphs: [], underlined: true };
  /** The number of the text the page has. */
  let text = 0;
  const send = (request: number | null): void => {
    post({ type: 'edits', text, request, edits: editor.edits(), typed: editor.typedCount(), review: editor.proposals.review() });
  };
  let selected = false;
  /** What the text is to its work, as the screen says; a note and a document are no part. */
  const release = { part: false, textOnly: true, dash: false };
  let editable = true;
  const editor: ProseEditor = new ProseEditor({
    element,
    label: es.editor.label,
    placeholder: es.docViews.editorPlaceholder,
    drawers: PHONE_DRAWERS,
    part: () => release.part,
    textOnly: () => release.textOnly,
    dash: () => release.part && release.dash,
    onEdit: () => {
      post({ type: 'edit', typed: editor.typedCount() });
      if (timer !== null) clearTimeout(timer);
      timer = setTimeout(() => {
        timer = null;
        send(null);
      }, pause);
    },
    onSelection: () => {
      const words = editor.comments.selection() !== null;
      if (words !== selected) post({ type: 'selected', words });
      selected = words;
    },
    // The names of the roots are drawn over the text: the screen asks the engine for them after a pause and sends them in.
    mentionsChanged: () => undefined,
    onComment: (id) => post({ type: 'leaf', id }),
    // The handles and drag of blocks are the desktop's pointer tools; the phone has none of them yet.
    blocks: false,
    mediaBoxes: true,
    // The check itself is the screen's (it asks the engine); the page tells when the text moved, and where the menu of a word opens.
    // A finger has no right click, so pressing a marked word opens it.
    spelling: {
      open: (target) => collected.underlined && post({ type: 'spellMenu', target }),
      edited: (loaded) => {
        collected.version += 1;
        post({ type: 'spellEdited', whole: loaded === true });
      },
      tap: true,
    },
  });
  const dom = editor.dom();
  dom.addEventListener('focusin', () => post({ type: 'focus', focused: true }));
  dom.addEventListener('focusout', () => post({ type: 'focus', focused: false }));
  watchHold(dom, (index) => {
    const block = release.part && editable ? heldBlock(editor, index, release.textOnly) : null;
    if (block) post({ type: 'blockMenu', block });
  });

  const receive = (message: ToEditor): void => {
    try {
      switch (message.type) {
        case 'load':
          if (timer !== null) clearTimeout(timer);
          timer = null;
          editor.load(message.blocks, message.verse);
          if (message.over) editor.renumber(message.over);
          text = message.text;
          post({ type: 'loaded', blocks: message.blocks.length });
          break;
        case 'follow':
          editor.followOutside(message.blocks);
          text = message.text;
          post({ type: 'loaded', blocks: message.blocks.length });
          break;
        case 'renumber':
          editor.renumber(message.blocks);
          break;
        case 'request':
          if (timer !== null) clearTimeout(timer);
          timer = null;
          send(message.request);
          break;
        case 'acknowledge':
          editor.acknowledge(message.edits);
          break;
        case 'scheme':
          document.documentElement.dataset['scheme'] = message.scheme;
          break;
        case 'text':
          applyText(document.documentElement, message.text);
          break;
        case 'focus':
          editor.focus();
          break;
        case 'focusCaret':
          editor.focusCaret();
          break;
        case 'editable':
          editable = message.editable;
          editor.setEditable(message.editable);
          break;
        case 'bold':
        case 'italic':
          editor.writing.toggleMark(message.type);
          break;
        case 'insert':
          editor.writing.dictation(message.text);
          break;
        case 'release':
          Object.assign(release, { part: message.part, textOnly: message.textOnly, dash: message.dash });
          // The marks are drawn anew: nothing of the text changes.
          editor.change(editor.held().tr);
          break;
        case 'blockAct':
          actOnBlock(editor, message.act, message.index, release.textOnly);
          break;
        case 'block':
          editor.writing.block(message.id, NO_HOOKS);
          break;
        case 'quote':
          editor.writing.quote(message.words, message.source, message.href);
          break;
        case 'elsewhere':
          sayElsewhere(dom, message.names, message.words);
          break;
        case 'link':
          editor.writing.link(message.label, message.href);
          break;
        case 'typeAtEnd':
          typeAtEnd(editor, message.index, message.text);
          break;
        case 'selectText':
          selectText(editor, message.index, message.from, message.to);
          break;
        case 'comments':
          editor.comments.show(message.cards, message.active);
          break;
        case 'activate':
          editor.comments.activate(message.id);
          if (message.reveal && message.id) dom.querySelector(`[data-comment-id="${message.id}"]`)?.scrollIntoView({ block: 'center' });
          break;
        case 'applyComment':
          editor.proposals.apply(message.blocks, message.ranges, message.before, message.after);
          break;
        case 'mentions': {
          // The engine looked at every block, so the ledger starts again and draws all of the links.
          const ledger = new MentionLedger();
          const plan = ledger.plan(editor.mentions.blocks());
          ledger.apply(plan, message.marks);
          editor.mentions.show(ledger.all());
          break;
        }
        case 'norm':
          editor.norm.mark(message.slips, message.current);
          break;
        case 'applyNorm':
          editor.norm.clear();
          editor.norm.applyFix(message.slips, message.words);
          break;
        case 'unknownNames':
          editor.spelling.showUnknownNames(message.words);
          break;
        case 'found':
          showFound(dom, message.mark);
          break;
        case 'versions':
          if (message.places.length === 0) editor.hideVersions();
          else if (!editor.showVersions(message.places, versionScreen(message.words, (choice) => post({ type: 'version', choice })))) post({ type: 'version', choice: 'refused' });
          break;
        case 'spellGo': {
          const target = editor.spelling.reveal(message.index);
          if (target) post({ type: 'spellMenu', target });
          break;
        }
        case 'ask':
          post({ type: 'answer', request: message.request, answer: answerOf(editor, message.question, collected) });
          break;
      }
    } catch (error) {
      post({ type: 'error', request: 'request' in message ? message.request : null, message: error instanceof Error ? error.message : String(error) });
    }
  };

  return {
    receive,
    editor,
    destroy: () => {
      if (timer !== null) clearTimeout(timer);
      editor.destroy();
    },
  };
}

/** The box of a file that is not here says where it is, in place of the file's name. */
function sayElsewhere(dom: HTMLElement, names: readonly string[], words: string): void {
  for (const name of dom.querySelectorAll('figure[data-kind="video"] .vv-media-missing span')) {
    if (names.includes(name.textContent ?? '')) name.textContent = words;
  }
}

/** What the last spelling request collected, and whether the text has moved since: positions are only good for the text they were read in. */
interface Collected {
  token: number;
  /** Counts every change of the text. */
  version: number;
  /** The version the paragraphs were collected at. */
  seen: number;
  paragraphs: PositionedParagraph[];
  /** False when this tree goes without underlines: a word with no mark to see opens nothing. */
  underlined: boolean;
}

/** What the editor holds that the screen asks for. */
function answerOf(editor: ProseEditor, question: Question, collected: Collected): Answer {
  switch (question.kind) {
    case 'selection': {
      const selection = editor.comments.selection();
      return { kind: 'selection', selection: selection ? { ranges: selection.ranges, quote: selection.quote } : null };
    }
    case 'mentionBlocks':
      return { kind: 'mentionBlocks', blocks: editor.mentions.blocks() };
    case 'normSteps':
      return { kind: 'normSteps', ...normSteps(editor, question.slips, question.guesses) };
    case 'passage':
      return { kind: 'passage', ranges: editor.selection.forReview() };
    case 'normPlacements':
      return { kind: 'normPlacements', placements: editor.norm.commentPlacements(question.slips) };
    case 'review':
      return { kind: 'review', review: editor.proposals.review(), paragraphs: editor.mentions.blocks().length };
    case 'spellParagraphs': {
      const { whole, paragraphs } = editor.spelling.paragraphs(question.whole);
      collected.token += 1;
      collected.seen = collected.version;
      collected.paragraphs = paragraphs;
      return { kind: 'spellParagraphs', token: collected.token, whole, paragraphs: paragraphs.map(({ id, text }) => ({ id, text })) };
    }
    case 'spellShow': {
      // An answer to an older collection describes text that has moved on: it draws nothing.
      if (question.token !== collected.token || collected.seen !== collected.version) return { kind: 'spellShow', drawn: false, count: editor.spelling.words().length, words: editor.spelling.words() };
      collected.underlined = question.underlined;
      editor.spelling.underline(question.underlined);
      const ranges = new Map<string, SpellingRange[]>(question.results.map(({ id, ranges: found }) => [id, found]));
      const count = editor.spelling.show(question.whole, collected.paragraphs, ranges);
      return { kind: 'spellShow', drawn: true, count, words: editor.spelling.words() };
    }
    case 'spellReplace':
      return { kind: 'spellReplace', done: editor.spelling.replace(question.target, question.text) };
    case 'spellTargets':
      return { kind: 'spellTargets', targets: editor.spelling.targets() };
    case 'draftCursor':
      return { kind: 'draftCursor', cursor: editor.slots.draftCursor() };
  }
}

/** The sentences «Uno a uno» shows: a marked word with no guess is left to its own menu, as on the desktop. */
function normSteps(editor: ProseEditor, slips: readonly NormSlip[], guesses: Record<string, string>) {
  const spelled = editor.spelling.targets().flatMap((target) => {
    const correction = guesses[target.word];
    const passage = correction === undefined ? null : editor.norm.spelledPassage(target, correction);
    return passage && correction !== undefined ? [{ target, correction, passage }] : [];
  });
  return {
    spelled,
    slips: slips.flatMap((slip) => {
      const passage = editor.norm.passage(slip);
      return passage ? [{ slip, passage }] : [];
    }),
  };
}

/** Types at the end of a top-level block with the editor's own commands: the same transaction a key press makes. */
function typeAtEnd(editor: ProseEditor, index: number, text: string): void {
  const nodes = editor.dom().querySelectorAll(':scope > *');
  const node = nodes.item(index);
  if (!node) throw new Error(`no block ${index}`);
  const selection = window.getSelection();
  if (!selection) throw new Error('no selection');
  editor.focus();
  const range = document.createRange();
  range.selectNodeContents(node);
  range.collapse(false);
  selection.removeAllRanges();
  selection.addRange(range);
  // The page reports a moved selection with this event; ProseMirror reads the caret from it.
  document.dispatchEvent(new Event('selectionchange'));
  editor.writing.dictation(text);
}

/** The text node and the offset in it where the `at`th character of a block's text sits. */
function pointIn(node: Node, at: number): { node: Node; offset: number } {
  const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
  let left = at;
  for (let text = walker.nextNode(); text; text = walker.nextNode()) {
    const length = text.textContent?.length ?? 0;
    if (left <= length) return { node: text, offset: left };
    left -= length;
  }
  throw new Error(`no character ${at}`);
}

/** Selects part of a top-level block's text through the page's own selection, which ProseMirror reads as it reads a finger's. */
function selectText(editor: ProseEditor, index: number, from: number, to: number): void {
  const node = editor.dom().querySelectorAll(':scope > *').item(index);
  if (!node) throw new Error(`no block ${index}`);
  const selection = window.getSelection();
  if (!selection) throw new Error('no selection');
  // The page's own focus, not the editor's: that one moves the caret to the end on the next frame, over this selection.
  editor.dom().focus({ preventScroll: true });
  const start = pointIn(node, from);
  const end = pointIn(node, to);
  const range = document.createRange();
  range.setStart(start.node, start.offset);
  range.setEnd(end.node, end.offset);
  selection.removeAllRanges();
  selection.addRange(range);
  document.dispatchEvent(new Event('selectionchange'));
}
