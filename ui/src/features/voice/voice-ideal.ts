import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { VoicePassage } from '../../engine/bindings';
import { markdownLine } from '../../rules/markdown';
import { changedOn, counted, fieldOutcome, newestFirst, voiceDay } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';
import { GoToSentence } from './go-to-sentence';
import { type SaveField, VoiceField } from './voice-field';

/** The ideal voice: what the author declares in their own words, and the passages marked «Esto es», each with its note. */
@Component({
  selector: 'vv-voice-ideal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiMenu, KiMenuItem, VoiceField],
  templateUrl: './voice-ideal.html',
  styleUrls: ['./voice-common.css', './voice-ideal.css'],
})
export class VoiceIdealEditor {
  protected readonly voice = inject(VoiceStore);
  protected readonly sentences = inject(GoToSentence);
  protected readonly copy = es.voice;
  protected readonly line = markdownLine;
  protected readonly hint = signal(false);
  private readonly passagesHead = viewChild<ElementRef<HTMLElement>>('passages');
  private readonly year = new Date().getFullYear();

  private readonly page = computed(() => {
    const page = this.voice.page();
    return page.at === 'ideal' ? page : null;
  });
  protected readonly kind = computed(() => {
    const page = this.page();
    return page ? this.voice.kind(page.kind) : null;
  });
  protected readonly listed = computed(() => newestFirst(this.kind()?.passages ?? []));
  /** Nothing to count says nothing: what else to do is said under the heading. */
  protected readonly count = computed(() => {
    const marked = this.listed().length;
    return marked ? counted(marked, this.copy.onePassage, this.copy.passages) : '';
  });
  protected readonly save = computed<SaveField>(() => {
    const kind = this.page()?.kind ?? '';
    return async (edits, was) => {
      const saved = await this.voice.change(kind, () => ({ type: 'declare', was, edits }));
      const now = this.voice.kind(kind);
      return fieldOutcome(saved, now ? { blocks: now.declaredBlocks, was: now.declared } : null, was);
    };
  });

  constructor() {
    afterRenderEffect(() => {
      if (this.page()?.part === 'passages') this.passagesHead()?.nativeElement.scrollIntoView({ block: 'start' });
    });
  }

  protected note(index: number, passage: VoicePassage, field: HTMLInputElement): void {
    const note = field.value.trim();
    const kind = this.kind()?.id;
    if (kind && note !== passage.note) void this.voice.change(kind, () => ({ type: 'setNote', index, text: passage.text, note }));
  }

  protected chose(event: Event, index: number, passage: VoicePassage): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    const kind = this.kind()?.id;
    if (value === 'go' && passage.at) void this.sentences.go(passage.at, passage.text);
    if (value === 'remove' && kind) void this.voice.change(kind, () => ({ type: 'removePassage', index, text: passage.text }));
  }

  protected useSentence(index: number, passage: VoicePassage, sentence: string): void {
    const kind = this.kind()?.id;
    if (kind) void this.voice.change(kind, () => ({ type: 'replacePassage', index, text: passage.text, with: sentence }));
  }

  protected keep(passage: VoicePassage): void {
    const kind = this.kind()?.id;
    if (kind) void this.voice.change(kind, () => ({ type: 'keepPassage', text: passage.text }));
  }

  protected meta(passage: VoicePassage): string {
    const place = passage.at?.label || passage.place;
    const moved = passage.at?.moved;
    if (moved) return `${place} · ${changedOn(moved, this.year)}`;
    return fill(this.copy.markedOn, { place, day: voiceDay(passage.date, this.year) });
  }
}
