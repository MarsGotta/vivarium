import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PreferenceCard } from '../../../engine/bindings';
import { AuthorPages } from '../../../state/shell/author-pages';
import { heldForm } from '../../../state/library/held-forms';
import { RulesStore } from '../../../state/voice/rules.store';
import { Waits } from '../../../shared/waits';

/** A rule the app proposes from a correction: the author names its kind of scene and accepts it, or discards it. */
@Component({
  selector: 'vv-proposal-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, Waits],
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
      <ki-button slot="actions" variant="primary" size="sm" [waits]="rules.busy()" (click)="decide(true, scene())">{{ copy.accept }}</ki-button>
      <ki-button slot="actions" variant="quaternary" size="sm" [waits]="rules.busy()" (click)="decide(false, null)">{{ copy.discard }}</ki-button>
    </ki-alert>
  `,
  styleUrl: './rules.css',
})
export class ProposalCard {
  readonly item = input.required<PreferenceCard>();
  protected readonly rules = inject(RulesStore);
  protected readonly copy = es.preferences;
  private readonly pages = inject(AuthorPages);
  private readonly chosen = heldForm<string | null>(
    () => `preference-scene/${this.item().id}`,
    () => ({ name: es.unsaved.where.preferences, show: () => this.pages.showRules('preferences') }),
    null,
  );

  protected scene(): string {
    return this.chosen() ?? this.item().scene;
  }

  protected strengthens(): string {
    return fill(this.copy.strengthens, { rule: this.item().strengthensRule ?? '' });
  }

  protected async decide(accept: boolean, scene: string | null): Promise<void> {
    if (await this.rules.decide(this.item().id, accept, scene)) this.chosen.drop();
  }

  protected choose(event: Event): void {
    if (event.target instanceof HTMLInputElement) this.chosen.set(event.target.value);
  }
}
