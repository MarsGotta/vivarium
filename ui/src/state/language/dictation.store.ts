import { Injectable, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { DictationEvent, DictationFailure, DictationModel, DictationSettings } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { DEFAULT_SHORTCUT, joinDictation, shortcutLabel } from '../../rules/language/dictation';
import { focusedField } from '../../rules/leave-field';
import { EditorBridge } from '../writing/editor-bridge';
import { heldForm } from '../library/held-forms';

type Phase = 'idle' | 'starting' | 'listening' | 'transcribing';

/** What the notice above the bottom bar says, when it is up. */
export type DictationNotice = 'noModel' | 'denied' | 'noMicrophone' | 'failed' | 'noField' | 'otherLanguage' | 'cut';

const QUIET = [0, 0, 0, 0, 0];
const FIELD = 'textarea, input';
const TEXT_INPUT = new Set(['text', 'search', 'url', 'email', 'tel', '']);
/** The elements that hold a line of a text written as prose. */
const LINE = 'p, h1, h2, h3, h4, h5, h6, pre';

function isInput(node: EventTarget | null): node is HTMLInputElement | HTMLTextAreaElement {
  if (node instanceof HTMLTextAreaElement) return !node.readOnly && !node.disabled;
  return node instanceof HTMLInputElement && TEXT_INPUT.has(node.type) && !node.readOnly && !node.disabled;
}

function isEditable(node: EventTarget | null): node is HTMLElement {
  return node instanceof HTMLElement && node.isContentEditable;
}

const takesText = (node: EventTarget | null): node is HTMLElement => isInput(node) || isEditable(node);

/** What a field stands for while it is drawn, when one element serves several things, as the box of the chat does each conversation. */
function standingFor(field: HTMLElement): string | null {
  const root = field.getRootNode();
  return (root instanceof ShadowRoot ? root.host : field).closest('[data-stands-for]')?.getAttribute('data-stands-for') ?? null;
}

/** The field a button or a Kimen element stands for: the element itself, or the field inside it. */
function fieldOf(host: HTMLElement): HTMLElement | null {
  const inner = host.shadowRoot?.querySelector(FIELD) ?? host.querySelector(FIELD);
  if (isInput(host) || isEditable(host)) return host;
  return isInput(inner) ? inner : null;
}

/**
 * Dictation as the author lives it: the model's download, the button and the shortcut, and the text
 * written into the field where she began, and never into another. The audio never reaches this side: the
 * app listens, recognizes and sends back only text.
 */
@Injectable({ providedIn: 'root' })
export class DictationStore {
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
  /** The last text field she used, or whose microphone she pressed. */
  private field: HTMLElement | null = null;
  /** The microphone ended before she did: the text that comes does not have what she said after. */
  private cut = false;
  /** The field where the words of this dictation go. */
  private destination: HTMLElement | null = null;
  /** Her caret in that field, or in the last one she used when there is no dictation: the selection may be elsewhere by then. */
  private caret: Range | null = null;
  /** What that field stood for when she began. */
  private stoodFor: string | null = null;
  readonly model = signal<DictationModel | null>(null);
  readonly phase = signal<Phase>('idle');
  readonly notice = signal<DictationNotice | null>(null);
  readonly settings = signal<DictationSettings>({ language: 'es', shortcut: DEFAULT_SHORTCUT });
  /** The shortcut as every hint shows it: `⌥ Espacio`. */
  readonly shortcutText = computed(() => shortcutLabel(this.settings().shortcut));
  /** The button of a field that started this dictation, or null when the shortcut or the bar did. */
  readonly owner = signal<HTMLElement | null>(null);
  /** The part whose text the words are for, or null when they are for another field. */
  readonly part = signal<string | null>(null);
  /** What she said that could not be written where she began, until she copies it or lets it go. */
  readonly unplaced = heldForm<string>(() => 'dictation', () => ({ name: es.unsaved.where.dictation }), '');
  /** When the microphone opened, in milliseconds. */
  readonly startedAt = signal(0);
  /** The last levels heard, oldest first, for the bars. */
  readonly levels = signal<number[]>(QUIET);
  /** The language the last text looked to be in, when it was not the one chosen. */
  readonly otherLanguage = signal<string | null>(null);
  readonly ready = computed(() => this.model()?.kind === 'ready');
  readonly active = computed(() => this.phase() !== 'idle');

  constructor() {
    void this.engine.dictationModel().then((model) => this.model.set(model)).catch(() => undefined);
    void this.engine.dictationSettings().then((settings) => this.settings.set(settings)).catch(() => undefined);
    void this.engine.onDictationSettings((settings) => this.settings.set(settings));
    void this.engine.onDictationModel((model) => this.model.set(model));
    void this.engine.onDictation((event) => this.onEvent(event));
    // The last text field the author used is where the words go, even after the button took the focus.
    document.addEventListener('focusin', (event) => {
      const target = event.composedPath()[0] ?? null;
      if (takesText(target)) this.field = target;
    });
    document.addEventListener('selectionchange', () => this.keepCaret());
  }

  private keepCaret(): void {
    const field = this.active() ? this.destination : this.field;
    const selection = document.getSelection();
    if (field && selection?.rangeCount && field.contains(selection.anchorNode)) this.caret = selection.getRangeAt(0).cloneRange();
  }

  download(): void {
    void this.engine.dictationDownload();
  }

  pause(): void {
    void this.engine.dictationPause();
  }

  remove(): void {
    void this.engine.dictationRemove();
  }

  /** Keeps a language or shortcut the author chose. Rejects when the engine refuses it. */
  async choose(next: DictationSettings): Promise<void> {
    this.settings.set(await this.engine.dictationSettings(next));
  }

  /** The button and the shortcut: start dictating, or stop. A button of a field passes itself and the field it stands for. */
  toggle(owner: HTMLElement | null = null, field: HTMLElement | null = null): void {
    if (this.phase() === 'idle') this.begin(owner, field);
    // Pressed again before the microphone opened, she means it to stop all the same.
    else if (this.phase() !== 'transcribing') this.finish();
  }

  /** Ends the dictation under way, if there is one, and waits for its words: whoever closes the app does not leave them behind. */
  async settle(): Promise<void> {
    while (this.active()) {
      if (this.phase() === 'listening') this.finish();
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
  }

  dismiss(): void {
    this.notice.set(null);
  }

  /** The button of the field she is dictating in has gone, and the field with it: the notice over the text tells of it from now on. */
  release(owner: HTMLElement): void {
    if (this.owner() === owner) this.owner.set(null);
  }

  /** The last field she used, or the open part when that one has gone; null when it takes no text now. */
  private target(): HTMLElement | null {
    const field = this.field?.isConnected ? this.field : (this.bridge.editor?.dom() ?? null);
    return takesText(field) ? field : null;
  }

  private begin(owner: HTMLElement | null, explicit: HTMLElement | null): void {
    this.notice.set(null);
    this.otherLanguage.set(null);
    this.cut = false;
    if (!this.ready()) {
      this.notice.set('noModel');
      return;
    }
    this.destination = explicit ? fieldOf(explicit) : this.target();
    if (!this.destination) {
      this.notice.set('noField');
      return;
    }
    this.field = this.destination;
    this.stoodFor = standingFor(this.destination);
    this.owner.set(owner);
    this.part.set(this.destination === this.bridge.editor?.dom() ? (this.bridge.place?.().branch ?? null) : null);
    this.levels.set(QUIET);
    this.phase.set('starting');
    this.engine.dictationStart().catch(() => this.end('failed'));
  }

  private finish(): void {
    this.phase.set('transcribing');
    this.engine.dictationStop().catch(() => this.end('failed'));
  }

  private end(notice: DictationNotice | null): void {
    this.phase.set('idle');
    this.owner.set(null);
    this.notice.set(notice);
  }

  private onEvent(event: DictationEvent): void {
    // The news reaches every window of the app: the words are for the one she began in.
    if (!this.active()) return;
    switch (event.kind) {
      case 'listening':
        if (this.phase() === 'starting') this.startedAt.set(Date.now());
        this.phase.update((phase) => (phase === 'starting' ? 'listening' : phase));
        break;
      case 'level':
        this.levels.update((levels) => [...levels.slice(1), event.level]);
        break;
      case 'otherLanguage':
        this.otherLanguage.set(event.language);
        break;
      case 'transcribing':
        this.phase.set('transcribing');
        break;
      case 'microphoneEnded':
        this.cut = true;
        break;
      case 'text':
        this.insert(event.text);
        this.end(this.aboutTheText());
        break;
      case 'failed':
        this.end(noticeOf(event.reason));
        break;
    }
  }

  /** What there is to say of the text that came, if anything: that there is no more of it goes before the language it looks to be in. */
  private aboutTheText(): DictationNotice | null {
    if (this.cut) return 'cut';
    return this.otherLanguage() ? 'otherLanguage' : null;
  }

  private insert(text: string): void {
    // Written where she began. Words that cannot go there any more are kept in sight.
    const said = text.trim();
    const field = this.destination;
    if (!said || !field) return;
    // She may be writing in another field by now, which keeps the keyboard.
    const writing = focusedField() === this.field ? this.field : field;
    if (!field.isConnected || !this.write(field, said)) {
      this.unplaced.set([this.unplaced(), said].filter(Boolean).join('\n'));
      return;
    }
    this.giveKeys(writing);
    // Asked with the keys back where she writes: a field that does not have them has been left already.
    if (isInput(field)) tellChange(field);
  }

  /** The keys go back to where she writes, with her caret in the text of the part. */
  private giveKeys(writing: HTMLElement | null): void {
    if (writing === this.bridge.editor?.dom()) this.bridge.editor?.focusCaret();
    else writing?.focus();
  }

  /** False when the field takes no text now, stands for something else, or is the text of the open part and that is another part. */
  private write(field: HTMLElement, text: string): boolean {
    if (standingFor(field) !== this.stoodFor) return false;
    const editor = this.bridge.editor;
    if (editor?.dom() === field) return this.part() === this.bridge.place?.().branch && editor.writing.dictation(text);
    if (isInput(field)) return insertIntoInput(field, text);
    // Another text drawn as prose, such as a paragraph open in its Vista or a root.
    return isEditable(field) && insertIntoProse(field, this.caret, text);
  }
}

/** Writes at the caret of a text field, as typing does for whatever listens to it. */
function insertIntoInput(field: HTMLInputElement | HTMLTextAreaElement, text: string): true {
  const start = field.selectionStart ?? field.value.length;
  const end = field.selectionEnd ?? start;
  const joined = joinDictation(field.value.slice(Math.max(0, start - 1), start), text);
  field.setRangeText(joined, start, end, 'end');
  field.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, inputType: 'insertText', data: joined }));
  return true;
}

/**
 * A field written from code tells no `change` when it is left, not even for what she had typed in it: it is told for it, once,
 * when she leaves it, or at once when the keys are elsewhere. Not with `execCommand`, which takes the keys from the field she
 * is in, and some save or close when they lose them.
 */
function tellChange(field: HTMLInputElement | HTMLTextAreaElement): void {
  // A `ki-*` field tells it from its element, and a `ki-textarea` passes none on from the textarea inside.
  const root = field.getRootNode();
  const teller = root instanceof ShadowRoot ? root.host : field;
  const tell = () => teller.dispatchEvent(new Event('change', { bubbles: true, composed: true }));
  if (focusedField() !== field) {
    tell();
    return;
  }
  const written = field.value;
  const told = () => {
    field.removeEventListener('blur', left);
    teller.removeEventListener('change', told);
  };
  const left = () => {
    told();
    // Written over since by the app, as when the field comes to stand for something else, there is nothing of hers to tell.
    if (field.value === written) tell();
  };
  field.addEventListener('blur', left);
  teller.addEventListener('change', told);
}

/** Writes at her caret in a field of prose, as typing does. */
function insertIntoProse(field: HTMLElement, kept: Range | null, text: string): boolean {
  // Focusing may leave the caret at the start of the text, and ProseMirror brings its own back only a moment later.
  field.focus();
  const caret = caretIn(field, kept);
  const selection = document.getSelection();
  selection?.removeAllRanges();
  selection?.addRange(caret);
  return document.execCommand('insertText', false, joinDictation(lineBefore(field, caret), text));
}

/** Her caret in the field, or the end of its last line when there is none: a text loaded again drops the range onto the field itself. */
function caretIn(field: HTMLElement, kept: Range | null): Range {
  if (kept && kept.startContainer !== field && field.contains(kept.startContainer)) return kept;
  const end = document.createRange();
  end.selectNodeContents([...field.querySelectorAll(LINE)].at(-1) ?? field);
  end.collapse(false);
  return end;
}

/** What the line holds before the caret, which says whether the words need a space. */
function lineBefore(field: HTMLElement, caret: Range): string {
  const at = caret.startContainer;
  const line = (at instanceof Element ? at : at.parentElement)?.closest(LINE);
  const range = document.createRange();
  range.selectNodeContents(line && field.contains(line) ? line : field);
  range.setEnd(at, caret.startOffset);
  return range.toString();
}

function noticeOf(reason: DictationFailure): DictationNotice {
  switch (reason) {
    case 'noModel': return 'noModel';
    case 'permissionDenied': return 'denied';
    case 'noMicrophone': return 'noMicrophone';
    case 'failed': return 'failed';
  }
}
