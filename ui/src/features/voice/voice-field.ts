import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, ViewEncapsulation, afterNextRender, computed, effect, inject, input, signal, untracked, viewChild } from '@angular/core';
import { KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ProseEditor } from '../../editor/prose-editor';
import type { Block, BlockEdit } from '../../engine/bindings';
import type { FieldSaved } from '../../rules/voice/voice';
import { blockKey, blockOfEdit } from '../../rules/writing/blocks';
import { TextMenuStore } from '../../state/language/text-menu.store';
import { type Unwritten, type VoicePage, VoiceStore } from '../../state/voice/voice.store';

/**
 * Writes what a field holds over `was`, and answers with what the file holds now; `changed` when the file says something else
 * than `was`, and then nothing was written; `waits` when it goes to the file later, with the rest of what it is part of; and null
 * when it could not be written.
 */
export type SaveField = (edits: BlockEdit[], was: string) => Promise<FieldSaved | { readonly changed: FieldSaved } | 'waits' | null>;

/** The pause without typing that saves a field of the voice. */
const PAUSE_MS = 800;

const words = (blocks: readonly Block[]): string => JSON.stringify(blocks.map(blockKey));

/** The words held anywhere in blocks or edits, without the blanks a file may not keep. */
function said(value: unknown): string {
  if (Array.isArray(value)) return value.map(said).join('');
  if (typeof value !== 'object' || value === null) return '';
  return Object.entries(value).map(([key, held]) => (key === 'text' && typeof held === 'string' ? held.replace(/\s+/g, '') : said(held))).join('');
}

interface Target {
  readonly key: string;
  readonly save: SaveField;
  /** Where the field is, for the way back to it. */
  readonly page: VoicePage;
  /** The Markdown the text in the editor was read from. */
  was: string;
  /** The words in no file that are in the editor. Others may come under the same key, when traits change place. */
  holds: Unwritten | undefined;
}

/**
 * A text of the voice, written like any document: no Markdown in sight, saved after a pause, ⌘Z undoes, «/» offers the blocks,
 * and a selection brings bold, italic, list and link.
 */
@Component({
  selector: 'vv-voice-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton],
  templateUrl: './voice-field.html',
  styleUrl: './voice-field.css',
})
export class VoiceField {
  /** Which field this is: another key is another text. */
  readonly key = input.required<string>();
  readonly blocks = input.required<readonly Block[]>();
  readonly markdown = input.required<string>();
  readonly label = input.required<string>();
  readonly placeholder = input('');
  readonly save = input.required<SaveField>();
  protected readonly copy = es.voice;
  protected readonly notice = computed(() => {
    const now = this.changed();
    if (now === null) return null;
    return now ? fill(es.unsaved.changed, { text: now }) : es.unsaved.changedEmpty;
  });
  protected readonly tools = signal<{ top: number; left: number } | null>(null);
  /** One menu at a time: the bar stands aside while the menu of the right button is open. */
  protected readonly bar = computed(() => (this.menu.open() ? null : this.tools()));
  protected readonly linking = signal(false);
  /** What the file says, when it changed under the words being written. */
  protected readonly changed = signal<string | null>(null);
  private readonly voice = inject(VoiceStore);
  private readonly menu = inject(TextMenuStore);
  private readonly host = viewChild.required<ElementRef<HTMLElement>>('editor');
  private readonly ready = signal(false);
  private prose: ProseEditor | null = null;
  /** The text the editor holds, and where it is written. */
  private target: Target | null = null;
  /** What was last loaded, so the same text does not start its history again. */
  private loaded = '';
  /** Writes on their way: until they answer, the words here are not replaced by what is read. */
  private writing = 0;
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor() {
    afterNextRender(() => this.build());
    effect(() => {
      const key = this.key();
      const blocks = this.blocks();
      if (this.ready()) untracked(() => this.show(key, blocks));
    });
    const off = this.voice.onFlush(() => this.write());
    inject(DestroyRef).onDestroy(() => {
      off();
      this.write();
      this.prose?.destroy();
    });
  }

  protected mark(mark: 'bold' | 'italic'): void {
    this.prose?.writing.toggleMark(mark);
  }

  protected list(): void {
    this.prose?.writing.toggleList();
  }

  protected link(event: Event): void {
    event.preventDefault();
    const field = (event.target as HTMLFormElement).querySelector('input');
    this.prose?.writing.setLink(field?.value.trim() ?? '');
    this.linking.set(false);
  }

  private build(): void {
    this.prose = new ProseEditor({
      element: this.host().nativeElement,
      label: this.label(),
      placeholder: this.placeholder(),
      onEdit: () => this.later(),
      onSelection: () => this.selected(),
      onComment: () => undefined,
      blocks: false,
    });
    this.ready.set(true);
  }

  /** Loads another text, or the same one when it changed from outside and nothing is being written here. */
  private show(key: string, blocks: readonly Block[]): void {
    const prose = this.prose;
    if (!prose) return;
    const same = this.target?.key === key;
    if (same && (this.timer !== null || this.changed() !== null || this.writing > 0 || prose.hasFocus())) return;
    if (!same) this.write();
    this.load(prose, key, blocks, same);
  }

  private load(prose: ProseEditor, key: string, blocks: readonly Block[], same: boolean): void {
    const next = words(blocks);
    const was = untracked(this.markdown);
    const holds = this.fill(prose, key, blocks, !same || next !== this.loaded);
    this.target = { key, save: this.save(), page: this.voice.page(), was, holds };
    this.loaded = next;
    const changed = holds !== undefined && holds.over !== was;
    this.changed.set(changed ? was : null);
    if (holds && !changed && !same) this.later();
  }

  /** Puts the text in the editor when it is read, or her words that are in no file; answers with those it holds. */
  private fill(prose: ProseEditor, key: string, blocks: readonly Block[], reads: boolean): Unwritten | undefined {
    if (!reads) return this.target?.holds;
    const kept = this.voice.unwritten(key);
    prose.load(kept?.words ?? blocks);
    return kept;
  }

  /** Writes after the pause, and not before the write on its way ends: over what the file said before that one, it would be refused. */
  private later(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = setTimeout(() => (this.writing > 0 ? this.later() : this.write()), PAUSE_MS);
  }

  /** Takes back the write that waits for the pause, and says whether there was one, or the last one wrote nothing. */
  private unsent(): boolean {
    const typed = this.timer !== null;
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
    return typed || this.notWritten();
  }

  /** Whether the file still has to get the words that are here, and says what it said when she wrote them. */
  private notWritten(): boolean {
    const { target } = this;
    return target !== null && this.writing === 0 && target.holds?.over === target.was && this.voice.unwritten(target.key) === target.holds;
  }

  private write(): void {
    if (!this.unsent()) return;
    const { prose, target } = this;
    if (!prose || !target) return;
    const edits = prose.edits();
    const typed = prose.typedCount();
    this.writing += 1;
    void target.save(edits, target.was).then((done) => {
      this.writing -= 1;
      if (done === 'waits' && !said(edits)) this.voice.dropUnwritten(target.key);
      else if (done === null || done === 'waits') this.keep(target, edits, target.was);
      else if ('changed' in done) this.refused(target, done.changed, edits);
      else this.wrote(target, done, edits, typed);
    });
  }

  /** Her words are in no file: they are kept, to be here when she comes back and for closing the app to ask about them. */
  private keep(target: Target, edits: BlockEdit[], over: string | null): void {
    const words = edits.map((edit) => blockOfEdit(edit, () => crypto.randomUUID())).filter((block) => block !== null);
    target.holds = { words, over };
    this.voice.keepUnwritten(target.key, target.page, target.holds);
  }

  private wrote(target: Target, saved: FieldSaved, edits: BlockEdit[], typed: number): void {
    // The file is read after it is written: one changed from outside in between is not taken as what was written here.
    if (said(saved.blocks) !== said(edits)) return this.refused(target, saved, edits);
    target.was = saved.was;
    this.voice.dropUnwritten(target.key);
    if (this.target !== target) return;
    this.changed.set(null);
    this.loaded = words(saved.blocks);
    if (this.prose?.typedCount() !== typed) return;
    this.prose.acknowledge(edits);
    this.prose.renumber(saved.blocks);
  }

  /**
   * Her words stay where she wrote them, and are told what the file says now: writing again puts hers over it. What she typed while
   * the write was on its way was written before she was told, so it waits with the rest.
   */
  private refused(target: Target, now: FieldSaved, edits: BlockEdit[]): void {
    target.was = now.was;
    this.keep(target, this.target === target && this.unsent() ? this.prose?.edits() ?? edits : edits, null);
    if (this.target === target) this.changed.set(now.was);
  }

  private selected(): void {
    const prose = this.prose;
    const at = prose?.selection.has() ? prose.selection.point() : null;
    this.tools.set(at);
    if (!at) this.linking.set(false);
  }
}
