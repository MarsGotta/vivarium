import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PreferenceCard } from '../../engine/bindings';
import { RulesStore } from '../../state/rules.store';

/** A rule the app proposes from a correction: the author names its kind of scene and accepts it, or discards it. */
@Component({
  selector: 'vv-proposal-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  template: `
    <ki-alert tone="neutral" [heading]="copy.proposalHeading">
      <span class="rule-title">{{ item().rule }}</span>
      @if (item().strengthensRule) { <span class="vv-meta"> · {{ strengthens() }}</span> }
      @if (item().before) { <div class="quote">{{ copy.before }}: «{{ item().before }}»</div> }
      @if (item().after) { <div class="quote">{{ copy.after }}: «{{ item().after }}»</div> }
      @if (!item().strengthens) {
        <label class="form">{{ copy.sceneField }}
          <input type="text" list="scene-kinds" [value]="scene()" [attr.placeholder]="copy.sceneHint" (input)="choose($event)" />
        </label>
      }
      <ki-button slot="actions" variant="primary" size="sm" [disabled]="rules.busy()" (click)="rules.decide(item().id, true, scene())">{{ copy.accept }}</ki-button>
      <ki-button slot="actions" variant="quaternary" size="sm" [disabled]="rules.busy()" (click)="rules.decide(item().id, false, null)">{{ copy.discard }}</ki-button>
    </ki-alert>
  `,
  styleUrl: './rules.css',
})
export class ProposalCard {
  readonly item = input.required<PreferenceCard>();
  protected readonly rules = inject(RulesStore);
  protected readonly copy = es.preferences;
  private readonly chosen = signal<string | null>(null);

  protected scene(): string {
    return this.chosen() ?? this.item().scene;
  }

  protected strengthens(): string {
    return fill(this.copy.strengthens, { rule: this.item().strengthensRule ?? '' });
  }

  protected choose(event: Event): void {
    if (event.target instanceof HTMLInputElement) this.chosen.set(event.target.value);
  }
}
