import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { LookUpIn, WordEntry } from '../../../engine/bindings';

/** What the Mac's dictionary says of a word, or what can be done when it does not have it (ClicDerechoEstados). No AI. */
@Component({
  selector: 'vv-word-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @if (entry(); as found) {
      <p class="vv-meta">{{ copy.source }}</p>
      <b class="word">{{ found.word }}</b>
      <p class="definition">{{ found.definition }}</p>
      <div class="actions">
        <ki-button variant="quaternary" size="xs" (click)="opened.emit('dictionary')">{{ copy.open }}</ki-button>
      </div>
    } @else {
      <b class="none">{{ none() }}</b>
      <div class="actions two">
        <ki-button variant="quaternary" size="xs" (click)="opened.emit('web')">{{ copy.web }}</ki-button>
        <ki-button variant="quaternary" size="xs" [disabled]="!canCreate()" (click)="createRoot.emit()">{{ copy.createRoot }}</ki-button>
      </div>
    }
  `,
  styles: `
    :host { display: block; box-sizing: border-box; width: 300px; padding: 14px 16px; outline: none; font-size: 13px; line-height: 20px; }
    p { margin: 0; }
    .word { font: 500 18px/26px var(--vv-font-prose); }
    .definition { margin: 2px 0 8px; color: var(--vv-ink-2); }
    .none { font-weight: 600; }
    .actions { margin-left: -8px; }
    .two { display: flex; gap: 4px; margin-top: 8px; }
  `,
  host: { role: 'dialog', tabindex: '-1', '[attr.aria-label]': 'copy.label' },
})
export class WordCard {
  readonly word = input.required<string>();
  readonly entry = input.required<WordEntry | null>();
  readonly canCreate = input(false);
  readonly opened = output<LookUpIn>();
  readonly createRoot = output();
  protected readonly copy = es.textMenu.card;
  protected readonly none = computed(() => fill(this.copy.none, { word: this.word() }));

  constructor() {
    const { nativeElement: card } = inject<ElementRef<HTMLElement>>(ElementRef);
    // The card has buttons to reach: the keyboard goes to it, and Esc gives it back to the text.
    afterNextRender(() => card.focus({ preventScroll: true }));
  }
}
