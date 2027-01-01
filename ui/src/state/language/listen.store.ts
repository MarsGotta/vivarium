import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import type { Sentence } from '../../editor/listen-marks';
import type { ProseEditor } from '../../editor/prose-editor';
import type { ListenSettings, SpeechControl, SpeechEvent, SpeechVoice } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

interface Playback {
  id: number | null;
  paused: boolean;
  ended: boolean;
}

interface Navigation {
  index: number;
  count: number;
  previous: number;
  next: number;
}

// A callback queued by macOS can arrive after this workspace has been closed.
let speechId = 0;
const START_TIMEOUT_MS = 10_000;

/** The Spanish voices when the Mac has any, otherwise all of them. */
function spokenVoices(voices: SpeechVoice[]): SpeechVoice[] {
  const spanish = voices.filter((voice) => voice.language.startsWith('es-'));
  return spanish.length > 0 ? spanish : voices;
}

@Injectable()
export class ListenStore {
  private readonly engine = inject(Engine);
  private readonly playback = signal<Playback | null>(null);
  private readonly navigation = signal<Navigation>({ index: -1, count: 0, previous: -1, next: -1 });
  private editor: ProseEditor | null = null;
  private generation = 0;
  private startTimeout: ReturnType<typeof setTimeout> | undefined;
  private readonly preferences = signal<ListenSettings>({ voice: null, speed: 1 });
  readonly voices = signal<readonly SpeechVoice[]>([]);
  readonly session = computed(() => {
    const playback = this.playback();
    return playback && { ...playback, ...this.navigation() };
  });
  readonly settings = this.preferences.asReadonly();
  readonly saving = signal(false);
  readonly error = signal<'playback' | 'settings' | null>(null);
  readonly voice = computed(() => {
    const voices = this.voices();
    const id = this.settings().voice;
    return voices.find((voice) => voice.id === id) ?? preferredVoice(voices);
  });

  constructor() {
    const destroy = inject(DestroyRef);
    let unlisten: (() => void) | undefined;
    void this.prepare().then(({ voices, stop }) => {
      if (destroy.destroyed) {
        stop();
        return;
      }
      unlisten = stop;
      this.voices.set(voices);
    }).catch(() => undefined);
    destroy.onDestroy(() => {
      this.stop();
      unlisten?.();
    });
  }

  private async prepare(): Promise<{ voices: SpeechVoice[]; stop: () => void }> {
    const voices = await this.engine.speechVoices();
    const stop = await this.engine.onSpeech((event) => this.onSpeech(event));
    return { voices: spokenVoices(voices), stop };
  }

  /** Reads the system's voices again, after the author may have downloaded more in System Settings. */
  async refreshVoices(): Promise<void> {
    try {
      this.voices.set(spokenVoices(await this.engine.speechVoices()));
    } catch {
      // The list the player already shows stays.
    }
  }

  /** Opens the macOS pane where voices are downloaded. */
  async openVoiceSettings(): Promise<void> {
    try {
      await this.engine.openSystemSettings('spokenContent');
    } catch {
      this.error.set('settings');
    }
  }

  async begin(editor: ProseEditor, selectionOnly: boolean): Promise<void> {
    const selection = selectionOnly ? editor.listening.selection() : null;
    if (!this.voice() || (selectionOnly && !selection) || !editor.listening.sentences(selection).length) return;
    this.stop();
    const generation = this.generation;
    this.editor = editor;
    editor.listening.show({ selection, sentence: null, highlight: false });
    const settings = await this.engine.listenSettings().catch(() => null);
    if (generation !== this.generation) return;
    if (settings) this.preferences.set(settings);
    this.play(0, false);
  }

  stop(): void {
    this.generation += 1;
    this.cancelUtterance();
    this.playback.set(null);
    this.editor?.listening.show(null);
    this.editor = null;
    this.error.set(null);
  }

  async choose(change: Partial<ListenSettings>): Promise<void> {
    if (this.saving()) return;
    this.saving.set(true);
    this.error.set(null);
    try {
      this.preferences.set(await this.engine.listenSettings({ ...this.settings(), voice: this.voice()?.id ?? null, ...change }));
    } catch {
      this.error.set('settings');
    } finally {
      this.saving.set(false);
    }
  }

  toggle(): void {
    const playback = this.playback();
    if (!playback) return;
    if (!playback.paused && playback.id !== null) {
      this.playback.set({ ...playback, paused: true });
      clearTimeout(this.startTimeout);
      this.send({ kind: 'pause', id: playback.id });
    } else if (playback.ended) {
      this.move(1, false);
    } else if (playback.id === null) {
      this.replay();
    } else {
      this.playback.set({ ...playback, paused: false });
      if (!this.editor?.listening.marks()?.highlight) this.watchStart(playback.id);
      this.send({ kind: 'resume', id: playback.id });
    }
  }

  move(direction: -1 | 1, paused = this.isPaused()): void {
    if (!this.playback()) return;
    const { previous, next } = this.navigation();
    const index = direction > 0 ? next : previous;
    if (index >= 0) this.play(index, paused);
    else if (direction > 0 && !paused) this.stop();
  }

  edited(): void {
    const marks = this.editor?.listening.marks();
    if (!marks?.sentence) return;
    const { sentences, current, sentence } = marks;
    const count = sentences.length;
    // If an edit changed a boundary or the spoken text, pick up at the edited sentence.
    // It may now start before the old utterance, for instance when two sentences join.
    const next = current >= 0
      ? current + 1
      : sentences.findIndex((item) => item.to > sentence.from);
    const previous = current >= 0 ? current - 1 : (next < 0 ? count : next) - 1;
    const index = current >= 0 ? current : (next >= 0 ? next : count - 1);
    this.navigation.set({ index, count, previous, next: next < count ? next : -1 });
  }

  private isPaused(): boolean {
    return this.playback()?.paused ?? false;
  }

  jump(position: number, fixedOffset?: number): void {
    const playback = this.playback();
    const marks = this.editor?.listening.marks();
    if (!playback || !marks) return;
    const index = marks.sentences.findIndex((sentence) => contains(sentence, position, fixedOffset));
    if (index >= 0 && index !== marks.current) this.play(index, playback.paused);
  }

  private replay(): void {
    const current = this.editor?.listening.marks()?.current ?? -1;
    this.play(current >= 0 ? current : this.navigation().next, false);
  }

  private play(index: number, paused: boolean): void {
    const editor = this.editor;
    if (!editor) return;
    const marks = editor.listening.marks();
    const voice = this.voice();
    const sentence = marks?.sentences[index];
    if (!marks || !voice || !sentence) {
      this.stop();
      return;
    }
    this.cancelUtterance();
    const id = paused ? null : ++speechId;
    this.playback.set({ id, paused, ended: false });
    editor.listening.show({ ...marks, sentence, highlight: paused });
    this.edited();
    if (id === null) {
      editor.listening.reveal();
      return;
    }
    this.watchStart(id);
    this.send({ kind: 'speak', id, text: sentence.text, voice: voice.id, speed: this.settings().speed });
  }

  private cancelUtterance(): void {
    clearTimeout(this.startTimeout);
    const id = this.playback()?.id;
    if (id != null) void this.engine.speechControl({ kind: 'stop', id }).catch(() => undefined);
  }

  private send(control: SpeechControl): void {
    void this.engine.speechControl(control).catch(() => this.fail(control.id));
  }

  private watchStart(id: number): void {
    this.startTimeout = setTimeout(() => this.fail(id), START_TIMEOUT_MS);
  }

  private fail(id: number): void {
    if (this.playback()?.id !== id) return;
    this.stop();
    this.error.set('playback');
  }

  private onSpeech({ id, phase }: SpeechEvent): void {
    const playback = this.playback();
    if (playback?.id !== id) return;
    clearTimeout(this.startTimeout);
    if (phase === 'started') {
      const marks = this.editor?.listening.marks();
      if (marks) this.editor?.listening.show({ ...marks, highlight: true });
      this.editor?.listening.reveal();
    } else if (phase === 'failed') {
      this.fail(id);
    } else if (playback.paused) {
      this.playback.set({ ...playback, ended: true });
    } else {
      this.move(1, false);
    }
  }
}

function preferredVoice(voices: readonly SpeechVoice[]): SpeechVoice | undefined {
  return voices.find((voice) => voice.name === 'Mónica' && voice.language === 'es-ES')
    ?? voices.find((voice) => voice.language === 'es-ES')
    ?? voices[0];
}

function contains(sentence: Sentence, position: number, fixedOffset?: number): boolean {
  if (sentence.fixed) {
    return sentence.from === position && fixedOffset !== undefined
      && fixedOffset >= sentence.fixed.from && fixedOffset <= sentence.fixed.to;
  }
  return position >= sentence.from && position <= sentence.to;
}
