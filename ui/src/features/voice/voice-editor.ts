import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { markdownLine } from '../../rules/markdown';
import { counted } from '../../rules/voice/voice';
import { VoiceStore } from '../../state/voice/voice.store';
import { VoiceIdealEditor } from './voice-ideal';
import { VoiceTraitPane } from './voice-trait';
import { Segments, type Segment } from '../../shared/segments';

/**
 * A voice edited in its own view: at the left the traits (or the two halves of the ideal one), at the right the open one.
 * Traits are ordered by dragging them or with ⌥↑ and ⌥↓; the ones on top weigh more.
 */
@Component({
  selector: 'vv-voice-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Segments, VoiceIdealEditor, VoiceTraitPane],
  templateUrl: './voice-editor.html',
  styleUrls: ['./voice-common.css', './voice-editor.css'],
})
export class VoiceEditor {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;
  protected readonly voices: readonly Segment<'current' | 'ideal'>[] = [{ value: 'current', label: es.voice.current }, { value: 'ideal', label: es.voice.ideal }];
  protected readonly line = markdownLine;
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly page = this.voice.page;
  protected readonly kind = computed(() => {
    const page = this.page();
    return page.at === 'current' || page.at === 'ideal' ? this.voice.kind(page.kind) : null;
  });
  protected readonly dragged = signal<number | null>(null);
  protected readonly over = signal<number | null>(null);
  protected readonly marked = computed(() => {
    const passages = this.kind()?.passages.length ?? 0;
    return passages ? counted(passages, this.copy.oneMarked, this.copy.nMarked) : '';
  });

  protected seg(at: 'current' | 'ideal'): void {
    const kind = this.kind()?.id;
    if (!kind) return;
    if (at === 'ideal') this.voice.go({ at, kind, part: 'declared' });
    else this.voice.go({ at, kind, index: 0, fresh: !this.kind()?.items.length });
  }

  protected open(index: number): void {
    const kind = this.kind()?.id;
    if (kind) this.voice.go({ at: 'current', kind, index, fresh: false });
  }

  protected add(): void {
    const kind = this.kind();
    if (kind) this.voice.go({ at: 'current', kind: kind.id, index: kind.items.length, fresh: true });
  }

  protected part(part: 'declared' | 'passages'): void {
    const kind = this.kind()?.id;
    if (kind) this.voice.go({ at: 'ideal', kind, part });
  }

  protected key(event: KeyboardEvent, index: number): void {
    const step = event.key === 'ArrowUp' ? -1 : event.key === 'ArrowDown' ? 1 : 0;
    if (!step) return;
    event.preventDefault();
    if (event.altKey) void this.move(index, index + step);
    else this.focus(index + step);
  }

  protected drag(event: DragEvent, index: number): void {
    this.dragged.set(index);
    event.dataTransfer?.setData('text/plain', String(index));
  }

  protected hover(event: DragEvent, index: number): void {
    if (this.dragged() === null) return;
    event.preventDefault();
    this.over.set(index);
  }

  protected drop(event: DragEvent, index: number): void {
    event.preventDefault();
    const from = this.dragged();
    this.done();
    if (from !== null) void this.move(from, index);
  }

  protected done(): void {
    this.dragged.set(null);
    this.over.set(null);
  }

  private async move(from: number, to: number): Promise<void> {
    const kind = this.kind();
    if (!kind || from === to || to < 0 || to >= kind.items.length) return;
    this.voice.flush();
    const moved = await this.voice.change(kind.id, (view) => {
      const at = this.voice.at(view, from);
      return at && { type: 'moveTrait', at, to };
    });
    if (!moved) return;
    this.voice.page.set({ at: 'current', kind: kind.id, index: to, fresh: false });
    this.focus(to);
  }

  private focus(index: number): void {
    requestAnimationFrame(() => this.element.querySelectorAll<HTMLElement>('.vz-li.trait')[index]?.focus());
  }
}
