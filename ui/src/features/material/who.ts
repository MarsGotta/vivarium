import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { CanonLineView } from '../../engine/bindings';
import { cueOf, whoOf } from '../../rules/material/canon';
import { initials } from '../../rules/names';

/** Who speaks a line; when nobody was said to, a press says who. */
@Component({
  selector: 'vv-line-who',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (line().speaker) {
      <span class="who" [class.mine]="mine()" [attr.data-ini]="ini()">{{ who() }}</span>
    } @else {
      <button type="button" class="who unknown" [attr.aria-label]="label()" (click)="edit.emit()">{{ who() }}</button>
    }
  `,
  styleUrl: './who.css',
})
export class LineWho {
  readonly line = input.required<CanonLineView>();
  /** No avatar, and the author's own questions in grey: how the material names who speaks. */
  readonly plain = input(false);
  readonly edit = output<void>();
  protected readonly mine = computed(() => this.plain() && this.line().speaker === es.material.me);
  protected readonly ini = computed(() => {
    const speaker = this.plain() ? null : this.line().speaker;
    return speaker ? initials(speaker) : null;
  });
  protected readonly who = computed(() => {
    const line = this.line();
    return whoOf(line.speaker, line.addressee) || cueOf(line.text).cue || es.canon.narration;
  });
  protected readonly label = computed(() => fill(es.canon.editFor, { id: this.line().id }));
}
