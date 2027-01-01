import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiProgress } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { OutlineSegment, OutlineView } from '../../../engine/bindings';
import { capitalized, documentName, unitsDone } from '../../../rules/documents/outline-views';
import { type Hint, HowToButton, HowToLine } from '../../../shared/how-to';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { InPlace } from '../in-place';

/** The work in one sentence, its title in italic; each stretch in an element of its own. */
@Component({
  selector: 'vv-outline-sentence',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@for (segment of segments(); track $index) {@switch (kind(segment)) {@case ('italic') {<i>{{ segment.text }}</i>} @case ('bold') {<b>{{ segment.text }}</b>} @default {<span>{{ segment.text }}</span>}}}`,
  styles: `:host { display: contents; }`,
})
export class OutlineSentence {
  readonly segments = input.required<readonly OutlineSegment[]>();

  protected kind(segment: OutlineSegment): 'italic' | 'bold' | 'plain' {
    return segment.italic ? 'italic' : segment.bold ? 'bold' : 'plain';
  }
}

/** The name the settings keep for the Recorrido's explanation. */
const HOW_TO = 'outline';

/**
 * The head of the Recorrido (DocEscaleta): the outline's name, the work in one sentence (a press writes in the outline's
 * paragraph where it is), how much is published, the «?» and, the first time, the line that says what can be done.
 */
@Component({
  selector: 'vv-outline-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiProgress, HowToButton, HowToLine, InPlace, OutlineSentence],
  template: `
    <div class="de-head">
      <div class="de-intro">
        <h1 class="de-title">{{ name() }}</h1>
        @if (outline().premiseBlock; as block) {
          <p class="de-sum" data-line [vvInPlace]="block"><vv-outline-sentence [segments]="outline().premise" /></p>
        } @else if (outline().premise.length) {
          <p class="de-sum"><vv-outline-sentence [segments]="outline().premise" /></p>
        }
      </div>
      <div class="de-stats">
        @if (!narrative()) {
          <span class="vv-meta de-approved">{{ approved() }}</span>
        } @else {
        <div class="de-pub">
          <span class="de-pub-row"><span>{{ publishedWord() }}</span><span class="de-pub-n">{{ ofTotal() }}</span></span>
          <ki-progress class="de-progress" [value]="outline().published" [max]="outline().units || 1" size="sm" [label]="done()" />
        </div>
        }
        <vv-how-to-button [view]="view" [label]="howToLabel()" />
      </div>
    </div>
    <vv-how-to [view]="view" [hints]="hints()" />
  `,
})
export class OutlineHead {
  readonly outline = input.required<OutlineView>();
  private readonly copy = es.outlineViews;
  private readonly openWork = inject(OpenWorkStore);
  protected readonly narrative = this.openWork.narrative;
  protected readonly approved = computed(() => {
    const { published, units, unitType } = this.outline();
    return fill(this.copy.ofTotalApproved, { n: String(published), m: String(units), units: unitType.plural, approved: agree(this.copy.approved, unitType.gender) });
  });
  protected readonly view = HOW_TO;
  protected readonly name = computed(() => documentName(this.openWork.work()?.documents, 'outline'));
  protected readonly howToLabel = computed(() => fill(this.copy.howTo, { name: this.name() }));
  protected readonly publishedWord = computed(() => capitalized(this.outline().states[0] ?? ''));
  protected readonly ofTotal = computed(() =>
    fill(this.copy.ofTotal, { n: String(this.outline().published), m: String(this.outline().units), units: this.outline().unitType.plural }),
  );
  protected readonly done = computed(() => unitsDone(this.outline()));
  protected readonly hints = computed((): Hint[] => {
    const { stationType, unitType } = this.outline();
    return [
      { act: this.copy.hintPoint, rest: this.copy.hintPointRest },
      { act: fill(agree(this.copy.hintOpen, stationType.gender), { noun: stationType.noun }), rest: fill(this.copy.hintOpenRest, { units: unitType.plural }) },
      { act: this.copy.hintSummary, rest: this.copy.hintSummaryRest },
    ];
  });
}
