import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PropertyValueView, TemplatePropertyView } from '../../../engine/bindings';
import { type Kind, resolvePath, sinceOf } from '../../../rules/roots/properties';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { WorkStore } from '../../../state/writing/work.store';
import { wordsOfPart } from '../../../rules/roots/root-page';
import { SinceMenu } from './since-menu';
import { ValueList } from './value-list';
import { ValueMoment } from './value-moment';
import { ValueOption } from './value-option';
import { ValueRoot } from './value-root';
import { ValueText } from './value-text';

/** One value of a property on the detail: written in place, with since when it holds and where it comes from. */
@Component({
  selector: 'vv-value-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, SinceMenu, ValueList, ValueMoment, ValueOption, ValueRoot, ValueText],
  template: `
    @switch (kind()) {
      @case ('list') {
        <vv-value-list [label]="label()" [words]="value().words" [autofocus]="first()" (changed)="said.emit($event)" />
      }
      @case ('root') {
        <vv-value-root [words]="value().words" [template]="template()" [autofocus]="first()" (changed)="picked.emit($event)" />
      }
      @case ('option') {
        <vv-value-option [label]="label()" [words]="value().words" [options]="template()?.options ?? options()" [template]="template()" (changed)="picked.emit($event)" />
      }
      @case ('moment') {
        <vv-value-moment [name]="label()" [words]="value().words" (changed)="said.emit($event)" />
      }
      @default {
        <vv-value-text [label]="label()" [placeholder]="template()?.help ?? ''" [words]="value().words.join('\n')"
          [readonly]="kind() === null" [autofocus]="first()" (typed)="said.emit([$event])" />
      }
    }
    <div class="foot">
      @if (!gone()) {
        <vv-since-menu [since]="value().since" (chosen)="chosen.emit($event)" />
      }
      @if (draft()) {
        <span class="draft"><span class="vv-st" data-st="bor" aria-hidden="true"></span>{{ since.draft }}</span>
      }
      @if (source(); as from) {
        <a class="from" href="#" (click)="open($event, from.id)">{{ from.label }}</a>
      }
    </div>
    @if (gone(); as text) {
      <p class="vv-meta">{{ text }}</p>
      <div class="foot">
        <vv-since-menu [since]="value().since" [ask]="other()" (chosen)="chosen.emit($event)" />
        <ki-button variant="quaternary" size="xs" (click)="chosen.emit(null)">{{ since.always }}</ki-button>
      </div>
    }
  `,
  styleUrl: './value-card.css',
})
export class ValueCard {
  readonly kind = input.required<Kind | null>();
  readonly label = input.required<string>();
  readonly value = input.required<PropertyValueView>();
  readonly template = input<TemplatePropertyView | null>(null);
  /** The options of a property of this root alone. */
  readonly options = input<readonly string[]>([]);
  readonly first = input(false);
  /** What was written, and a root picked, which is saved at once. */
  readonly said = output<string[]>();
  readonly picked = output<string[]>();
  readonly chosen = output<string | null>();
  private readonly page = inject(RootPageStore);
  private readonly work = inject(WorkStore);
  protected readonly since = es.rootPage.since;
  private readonly at = computed(() => sinceOf(this.page.rootId(), this.value().since, this.page.nodes(), this.value().branch));
  protected readonly draft = computed(() => {
    const at = this.at();
    return at.kind === 'branch' && at.draft;
  });
  protected readonly gone = computed(() => {
    if (this.at().kind !== 'gone') return null;
    return fill(this.since.gone, wordsOfPart());
  });
  protected readonly other = computed(() => fill(this.since.chooseOther, wordsOfPart()));
  protected readonly source = computed(() => {
    const resource = this.page.page()?.sources.find((one) => one.id === this.value().source)?.resource;
    const id = resource ? resolvePath(this.page.rootId(), resource) : null;
    const node = this.page.nodes().find((one) => one.id === id);
    return node ? { id: node.id, label: fill(this.since.comesFrom, { where: node.code }) } : null;
  });

  protected open(event: Event, branch: string): void {
    event.preventDefault();
    void this.work.openBranch(branch);
  }
}
