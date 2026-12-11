import { Injectable, computed, inject, signal } from '@angular/core';
import type { DictationEvent, DictationFailure, DictationModel } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { joinDictation } from '../rules/dictation';
import { EditorBridge } from './editor-bridge';

type Phase = 'idle' | 'starting' | 'listening' | 'transcribing';

/** What the notice above the bottom bar says, when it is up. */
export type DictationNotice = 'noModel' | 'denied' | 'noMicrophone' | 'failed' | 'noField';

const TEXT_INPUT = new Set(['text', 'search', 'url', 'email', 'tel', '']);

function isInput(node: EventTarget | null): node is HTMLInputElement | HTMLTextAreaElement {
  if (node instanceof HTMLTextAreaElement) return !node.readOnly && !node.disabled;
  return node instanceof HTMLInputElement && TEXT_INPUT.has(node.type) && !node.readOnly && !node.disabled;
}

function isEditable(node: EventTarget | null): node is HTMLElement {
  return node instanceof HTMLElement && node.isContentEditable;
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
  readonly ready = computed(() => this.model()?.kind === 'ready');
  readonly active = computed(() => this.phase() !== 'idle');

  constructor() {
    void this.engine.dictationModel().then((model) => this.model.set(model)).catch(() => undefined);
    void this.engine.onDictationModel((model) => this.model.set(model));
    void this.engine.onDictation((event) => this.onEvent(event));
    // The last text field the author used is where the words go, even after the button took the focus.
    document.addEventListener('focusin', (event) => {
      const target = event.composedPath()[0] ?? null;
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

  /** The button and the shortcut: start dictating, or stop. */
  toggle(): void {
    if (this.phase() === 'idle') this.begin();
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

  private begin(): void {
    this.notice.set(null);
    if (!this.ready()) {
      this.notice.set('noModel');
      return;
    }
    if (!this.target()) {
      this.notice.set('noField');
      return;
    }
    this.field = this.target();
    this.phase.set('starting');
    this.engine.dictationStart().catch(() => this.end('failed'));
  }

  private finish(): void {
    this.phase.set('transcribing');
    this.engine.dictationStop().catch(() => this.end('failed'));
  }

  private end(notice: DictationNotice | null): void {
    this.phase.set('idle');
    this.notice.set(notice);
  }

  private onEvent(event: DictationEvent): void {
    switch (event.kind) {
      case 'listening':
        this.phase.update((phase) => (phase === 'starting' ? 'listening' : phase));
        break;
      case 'transcribing':
        this.phase.set('transcribing');
        break;
      case 'text':
        this.insert(event.text);
        this.end(null);
        break;
      case 'failed':
        this.end(noticeOf(event.reason));
        break;
    }
  }

  private insert(text: string): void {
    const field = this.target();
    if (!field) return;
    if (this.bridge.editor && field.closest('.vv-prose')) this.bridge.editor.insertDictation(text);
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
  field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: joined }));
}

function noticeOf(reason: DictationFailure): DictationNotice {
  switch (reason) {
    case 'noModel': return 'noModel';
    case 'permissionDenied': return 'denied';
    case 'noMicrophone': return 'noMicrophone';
    case 'failed': return 'failed';
  }
}
