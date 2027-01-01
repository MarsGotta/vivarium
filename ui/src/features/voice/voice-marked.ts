import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { VoiceStore, type Words } from '../../state/voice/voice.store';

/** The size the card takes, to keep it inside the window. */
const CARD = { width: 332, height: 160 };

/** Under the words, or over them when there is no room below. */
function under(words: Words): { left: number; top: number } {
  const top = words.bottom + CARD.height > window.innerHeight ? words.top - CARD.height : words.bottom + 8;
  return { left: Math.max(8, Math.min(words.left, window.innerWidth - CARD.width)), top: Math.max(8, Math.min(top, window.innerHeight - CARD.height)) };
}

/** What shows after «Esto es»: the passage is saved already; a note may go with it, and it can be undone. */
@Component({
  selector: 'vv-voice-marked',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @if (voice.marked(); as marked) {
      <div class="vv-pop" role="group" [attr.data-stands-for]="marked.kind + '/' + marked.text" [attr.aria-label]="copy.savedIdeal" [style.left.px]="spot()?.left" [style.top.px]="spot()?.top">
        <p role="status">{{ copy.savedIdeal }}</p>
        <input #note type="text" [placeholder]="copy.noteInput" [attr.aria-label]="copy.noteLabel" (keydown.enter)="done(note.value)" (keydown.escape)="done(note.value)" />
        <div>
          <ki-button variant="secondary" size="xs" (click)="done(note.value)">{{ copy.done }}</ki-button>
          <ki-button variant="quaternary" size="xs" (click)="undo()">{{ copy.undo }}</ki-button>
        </div>
      </div>
    }
  `,
  styles: `
    .vv-pop { position: fixed; z-index: 30; width: 300px; display: flex; flex-direction: column; gap: 8px; padding: 12px; line-height: 20px; }
    p { margin: 0; font-weight: 600; }
    input { box-sizing: border-box; width: 100%; min-height: 34px; padding: 0 10px; border: 1px solid var(--vv-line-2); border-radius: 8px; background: var(--vv-raised); color: var(--vv-ink); font: inherit; }
    div div { display: flex; gap: 6px; margin-top: 2px; }
  `,
})
export class VoiceMarked {
  protected readonly voice = inject(VoiceStore);
  protected readonly copy = es.voice;

  protected readonly spot = computed(() => {
    const marked = this.voice.marked();
    return marked ? under(marked.words) : null;
  });

  protected done(note: string): void {
    const marked = this.voice.marked();
    this.voice.marked.set(null);
    if (marked && note.trim()) {
      void this.voice.change(marked.kind, () => ({ type: 'setNote', index: marked.index, text: marked.text, note: note.trim() }));
    }
  }

  protected undo(): void {
    this.voice.marked.set(null);
    void this.voice.undo();
  }
}
