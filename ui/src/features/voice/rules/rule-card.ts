import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PreferenceCard } from '../../../engine/bindings';
import { shortDayYear } from '../../../rules/dates';
import { RulesStore } from '../../../state/voice/rules.store';
import { Waits } from '../../../shared/waits';

/** One of the author's rules: what it says, its before and after, and where it comes from. */
@Component({
  selector: 'vv-rule-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    <div class="rule">
      <span class="rule-title">{{ item().rule }}</span>
      @if (item().before || item().after) {
        <div class="example">
          @if (item().before) { <div class="quote">{{ copy.before }}: «{{ item().before }}»</div> }
          @if (item().after) { <div class="quote">{{ copy.after }}: «{{ item().after }}»</div> }
          @for (more of item().more; track $index) {
            <div class="quote">{{ copy.before }}: «{{ more.before }}» → {{ copy.after }}: «{{ more.after }}»</div>
          }
        </div>
      }
      <span class="vv-meta">{{ since() }}</span>
      <div class="form-actions">
        <ki-button variant="quaternary" size="xs" (click)="begin.emit(item())">{{ common.edit }}</ki-button>
        <ki-button variant="quaternary" size="xs" [waits]="rules.busy()" (click)="rules.remove(item().id)">{{ common.remove }}</ki-button>
      </div>
    </div>
  `,
  styleUrl: './rules.css',
})
export class RuleCard {
  readonly item = input.required<PreferenceCard>();
  readonly begin = output<PreferenceCard>();
  protected readonly rules = inject(RulesStore);
  protected readonly copy = es.preferences;
  protected readonly common = es.rules;

  /** «Desde el 9 dic 2026 · 2 correcciones · Cierre de la parte 2»: the day in short Spanish, the file keeps `2026-12-09`. */
  protected readonly since = computed(() => {
    const { item } = { item: this.item() };
    const times = item.times === 1 ? this.copy.oneTime : fill(this.copy.times, { n: String(item.times) });
    return [item.since ? fill(this.copy.since, { date: shortDayYear(item.since) }) : '', times, item.origin].filter(Boolean).join(' · ');
  });
}
