import { ProseEditor } from '../../../editor/prose-editor';
import type { RootChoice } from '../../../editor/prose-menu';
import type { SpellingTarget } from '../../../editor/spelling-marks';
import type { MenuPoint, PointedAt } from '../../../editor/text-at';
import { wordAt, wordsIn } from '../../../rules/language/text-menu';

/** A text of the window where the menu can open: an editor, a field or words that are only read. */
export interface TextPlace {
  readonly point: MenuPoint;
  readonly editable: boolean;
  readonly blocks: boolean;
  readonly selected: string;
  readonly word: string | null;
  readonly spelled: SpellingTarget | null;
  /** The roots the name under the pointer may be, when it is one. */
  readonly roots: () => Promise<readonly RootChoice[]>;
  readonly replace: (target: SpellingTarget, text: string) => void;
  /** Gives the keyboard back to the text, with what was selected in it. */
  readonly focus: () => void;
  /** The dialog the text is in, if any: what is outside it cannot be pressed while it is open. */
  readonly dialog: Element | null;
}

type Field = HTMLInputElement | HTMLTextAreaElement;

interface Selected {
  readonly words: string;
  readonly range: Range | null;
}

/** What was selected before the right button went down. WebKit selects the word under it before the page hears of it. */
export interface HeldSelection extends Selected {
  readonly field: { readonly element: Field; readonly start: number; readonly end: number } | null;
}

const FIELDS = 'textarea, input:not([type]), input[type="text"], input[type="search"], input[type="url"]';
/** Words that are there to be read, where the menu opens with nothing selected. */
const READING = '.vv-prose, ki-markdown, vv-document-frame, vv-version-reader, [data-reading]';
const CONTROLS = 'button, ki-button, ki-icon-button, ki-menu, [role="tab"], [role="menuitem"]';

const elementsOf = (event: Event): Element[] => event.composedPath().filter((node) => node instanceof Element);
const rootsOf = (event: Event): ShadowRoot[] => event.composedPath().filter((node) => node instanceof ShadowRoot);
const fieldOf = (element: Element | undefined): Field | null => element?.closest<Field>(FIELDS) ?? null;

/** The words selected in the page now, also inside a component that keeps its own tree. */
function selectionIn(shadowRoots: ShadowRoot[]): Selected {
  const found = window.getSelection()?.getComposedRanges({ shadowRoots })[0];
  if (!found) return { words: '', range: null };
  const range = document.createRange();
  range.setStart(found.startContainer, found.startOffset);
  range.setEnd(found.endContainer, found.endOffset);
  return { words: range.toString(), range };
}

export function holdSelection(event: Event): HeldSelection {
  const element = fieldOf(elementsOf(event)[0]);
  const field = element && { element, ...spanOf(element) };
  return { ...selectionIn(rootsOf(event)), field };
}

/**
 * Puts the selection back as she had it, before the text under the pointer reads the one WebKit made; whether there was something to
 * put back, which is that she pressed outside of what was selected.
 */
export function restoreSelection(event: Event, held: HeldSelection): boolean {
  if (fieldOf(elementsOf(event)[0])) return false;
  const now = selectionIn(rootsOf(event));
  if (same(now.range, held.range)) return false;
  const selection = window.getSelection();
  if (held.range) selection?.setBaseAndExtent(held.range.startContainer, held.range.startOffset, held.range.endContainer, held.range.endOffset);
  else selection?.removeAllRanges();
  return true;
}

function same(one: Range | null, other: Range | null): boolean {
  if (!one || !other) return one === other;
  return one.startContainer === other.startContainer && one.startOffset === other.startOffset
    && one.endContainer === other.endContainer && one.endOffset === other.endOffset;
}

/** The text the right button was pressed on; null where there are no words to act on. `moved` is that she pressed outside the selection. */
export function placeAt(event: MouseEvent, held: HeldSelection | null, moved: boolean): TextPlace | null {
  const path = elementsOf(event);
  const element = path[0];
  if (!element) return null;
  const at = { element, left: event.clientX, top: event.clientY };
  const field = fieldOf(element);
  if (field) return fieldPlace(field, pointAt(at), held);
  const editor = ProseEditor.at(element);
  return editor ? editorPlace(editor, at) : readPlace(path, at, moved ? { words: '', range: null } : selectionIn(rootsOf(event)));
}

/** The text a mark is in, with the menu under the mark. */
export function placeOn(element: HTMLElement): TextPlace | null {
  const editor = ProseEditor.at(element);
  return editor && editorPlace(editor, { element, left: 0, top: 0 });
}

/** The text a key was pressed in, or the words selected when it was in none; null when it belongs to something else. */
export function placeAtCaret(event: KeyboardEvent): TextPlace | null {
  const pressed = elementsOf(event)[0];
  const field = pressed?.matches(FIELDS) ? (pressed as Field) : null;
  if (field) {
    const { left, top, bottom } = field.getBoundingClientRect();
    return fieldPlace(field, { left, top: bottom, above: top }, null);
  }
  const editor = pressed && ProseEditor.at(pressed);
  if (editor) return editorPlace(editor, null);
  // A row, a card or a button that has the keyboard keeps its own keys.
  return pressed === document.body ? selectedPlace() : null;
}

function selectedPlace(): TextPlace | null {
  const shadowRoots = [...document.querySelectorAll('ki-markdown')].flatMap(({ shadowRoot }) => (shadowRoot ? [shadowRoot] : []));
  const { words, range } = selectionIn(shadowRoots);
  if (!range || !words.trim()) return null;
  const { left, top, bottom } = range.getBoundingClientRect();
  const parent = range.startContainer.parentElement;
  return { ...ONLY_READ, point: { left, top: bottom, above: top }, selected: words, word: null, dialog: parent && dialogOf(pathOf(parent)) };
}

const pointAt = ({ left, top }: PointedAt): MenuPoint => ({ left, top, above: top });

const dialogOf = (path: readonly Element[]): Element | null =>
  path.find((element) => element.matches('ki-dialog')) ?? path.find((element) => element.matches('dialog')) ?? null;

function pathOf(element: Element): Element[] {
  const path: Element[] = [];
  for (let node: Node | null = element; node; node = node instanceof ShadowRoot ? node.host : node.parentNode) {
    if (node instanceof Element) path.push(node);
  }
  return path;
}

function editorPlace(editor: ProseEditor, at: PointedAt | null): TextPlace {
  const { mention, ...text } = editor.menu.textAt(at);
  editor.focusCaret();
  return {
    ...text,
    editable: editor.isEditable(),
    blocks: editor.menu.takesFiles(),
    roots: () => (mention ? editor.menu.rootsAt(mention) : Promise.resolve([])),
    replace: (target, words) => editor.spelling.replace(target, words),
    focus: () => editor.focusCaret(),
    dialog: dialogOf(pathOf(editor.dom())),
  };
}

/** What only an editor has. */
const PLAIN = { blocks: false, spelled: null, roots: () => Promise.resolve([]), replace: () => undefined };
const ONLY_READ = { ...PLAIN, editable: false, focus: () => undefined };

function fieldPlace(field: Field, point: MenuPoint, held: HeldSelection | null): TextPlace {
  const { start, end, word } = fieldSelection(field, held);
  field.focus({ preventScroll: true });
  field.setSelectionRange(start, end);
  return {
    ...PLAIN,
    point,
    editable: !field.readOnly && !field.disabled,
    selected: field.value.slice(start, end),
    word,
    focus: () => field.focus({ preventScroll: true }),
    dialog: dialogOf(pathOf(field)),
  };
}

/** What was selected in the field stays when the press was inside it; otherwise the caret goes to the word pressed. */
function fieldSelection(field: Field, held: HeldSelection | null): { start: number; end: number; word: string | null } {
  const { start, end } = spanOf(field);
  const moved = start < end && held?.field?.element === field && (held.field.start !== start || held.field.end !== end);
  const word = moved ? wordAt(field.value.slice(start, end), 0) : wordAt(field.value, end);
  return { start: moved ? end : start, end, word: word?.word ?? null };
}

const spanOf = (field: Field): { start: number; end: number } => ({ start: field.selectionStart ?? 0, end: field.selectionEnd ?? 0 });

function readPlace(path: readonly Element[], at: PointedAt, { words, range }: Selected): TextPlace | null {
  const inSelection = words !== '' && (range?.intersectsNode(at.element) ?? false);
  const word = path.some((node) => node.matches(CONTROLS)) ? null : wordUnder(at);
  if (!inSelection && (word === null || !path.some((node) => node.matches(READING)))) return null;
  return { ...ONLY_READ, point: pointAt(at), selected: inSelection ? words : '', word, dialog: dialogOf(path) };
}

/** The word of an element's own text whose letters are under the pointer. */
function wordUnder({ element, left, top }: PointedAt): string | null {
  const range = document.createRange();
  const under = (node: Text, start: number, end: number): boolean => {
    range.setStart(node, start);
    range.setEnd(node, end);
    return [...range.getClientRects()].some((box) => left >= box.left && left <= box.right && top >= box.top && top <= box.bottom);
  };
  for (const node of element.childNodes) {
    if (!(node instanceof Text)) continue;
    const found = wordsIn(node.data).find(({ start, end }) => under(node, start, end));
    if (found) return found.word;
  }
  return null;
}
