import { Injectable, computed, inject, signal } from '@angular/core';
import type { DictationEvent, DictationFailure, DictationModel, DictationSettings } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { DEFAULT_SHORTCUT, joinDictation, shortcutLabel } from '../rules/dictation';
import { EditorBridge } from './editor-bridge';

type Phase = 'idle' | 'starting' | 'listening' | 'transcribing';

/** What the notice above the bottom bar says, when it is up. */
export type DictationNotice = 'noModel' | 'denied' | 'noMicrophone' | 'failed' | 'noField' | 'otherLanguage';

const QUIET = [0, 0, 0, 0, 0];
const FIELD = 'textarea, input';
const TEXT_INPUT = new Set(['text', 'search', 'url', 'email', 'tel', '']);

function isInput(node: EventTarget | null): node is HTMLInputElement | HTMLTextAreaElement {
  if (node instanceof HTMLTextAreaElement) return !node.readOnly && !node.disabled;
  return node instanceof HTMLInputElement && TEXT_INPUT.has(node.type) && !node.readOnly && !node.disabled;
}

function isEditable(node: EventTarget | null): node is HTMLElement {
  return node instanceof HTMLElement && node.isContentEditable;
}

/** The field a button or a Kimen element stands for: the element itself, or the field inside it. */
function fieldOf(host: HTMLElement): HTMLElement | null {
  const inner = host.shadowRoot?.querySelector(FIELD) ?? host.querySelector(FIELD);
  if (isInput(host) || isEditable(host)) return host;
  return isInput(inner) ? inner : null;
}

/**
 * Dictation as the author lives it: the model's download, the button and the shortcut, and the text
 * written into the field that was active. The audio never reaches this side: the app listens, recognizes
 * and sends back only text.
 */
@Injectable({ providedIn: 'root' })
export class DictationStore {
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
  private field: HTMLElement | null = null;
  readonly model = signal<DictationModel | null>(null);
  readonly phase = signal<Phase>('idle');
  readonly notice = signal<DictationNotice | null>(null);
  readonly settings = signal<DictationSettings>({ language: 'es', shortcut: DEFAULT_SHORTCUT });
  /** The shortcut as every hint shows it: `⌥ Espacio`. */
  readonly shortcutText = computed(() => shortcutLabel(this.settings().shortcut));
  /** The button of a field that started this dictation, or null when the shortcut or the bar did. */
  readonly owner = signal<HTMLElement | null>(null);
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
      if (this.owner()) return;
      if (isInput(target) || isEditable(target)) this.field = target;
    });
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
    else if (this.phase() === 'listening') this.finish();
  }

  dismiss(): void {
    this.notice.set(null);
  }

  /** The field the words will go to, or null when there is none. */
  private target(): HTMLElement | null {
    const field = this.field;
    if (field?.isConnected) return field;
    return this.bridge.editor?.dom() ?? null;
  }

  private begin(owner: HTMLElement | null, explicit: HTMLElement | null): void {
    this.notice.set(null);
    this.otherLanguage.set(null);
    if (!this.ready()) {
      this.notice.set('noModel');
      return;
    }
    const own = explicit ? fieldOf(explicit) : null;
    if (explicit && !own) {
      this.notice.set('noField');
      return;
    }
    if (!own && !this.target()) {
      this.notice.set('noField');
      return;
    }
    this.owner.set(owner);
    this.field = own ?? this.target();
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
      case 'text':
        this.insert(event.text);
        this.end(this.otherLanguage() ? 'otherLanguage' : null);
        break;
      case 'failed':
        this.end(noticeOf(event.reason));
        break;
    }
  }

  private insert(text: string): void {
    const field = this.target();
    if (!field) return;
    // The caret may be in another text drawn as prose, such as a paragraph open in its Vista or a root: the words go there.
    if (this.bridge.editor?.dom().contains(field)) this.bridge.editor.insertDictation(text);
    else if (isInput(field)) insertIntoInput(field, text);
    else if (isEditable(field)) {
      field.focus();
      document.execCommand('insertText', false, joinDictation(field.textContent?.slice(-1) ?? '', text));
    }
  }
}

/** Writes at the caret of a text field, as typing does for whatever listens to it. */
function insertIntoInput(field: HTMLInputElement | HTMLTextAreaElement, text: string): void {
  const start = field.selectionStart ?? field.value.length;
  const end = field.selectionEnd ?? start;
  const joined = joinDictation(field.value.slice(Math.max(0, start - 1), start), text);
  if (!joined) return;
  field.focus();
  field.setRangeText(joined, start, end, 'end');
  field.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, inputType: 'insertText', data: joined }));
}

function noticeOf(reason: DictationFailure): DictationNotice {
  switch (reason) {
    case 'noModel': return 'noModel';
    case 'permissionDenied': return 'denied';
    case 'noMicrophone': return 'noMicrophone';
    case 'failed': return 'failed';
  }
}
