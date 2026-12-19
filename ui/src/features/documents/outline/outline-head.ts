import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon, KiIconButton, KiProgress, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { OutlineSegment, OutlineView } from '../../../engine/bindings';
import { capitalized, documentName, storyRange, unitsDone } from '../../../rules/outline-views';
import { WorkStore } from '../../../state/work.store';
import { InPlace } from '../in-place';

/** The work in one sentence, its title in italic and its roots drawn as mentions; each stretch in an element of its own. */
@Component({
  selector: 'vv-outline-sentence',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@for (segment of segments(); track $index) {@switch (kind(segment)) {@case ('root') {<span class="vv-mention">{{ segment.text }}</span>} @case ('italic') {<i>{{ segment.text }}</i>} @case ('bold') {<b>{{ segment.text }}</b>} @default {<span>{{ segment.text }}</span>}}}`,
  styles: `:host { display: contents; }`,
})
export class OutlineSentence {
  readonly segments = input.required<readonly OutlineSegment[]>();

  protected kind(segment: OutlineSegment): 'root' | 'italic' | 'bold' | 'plain' {
    if (segment.root) return 'root';
    return segment.italic ? 'italic' : segment.bold ? 'bold' : 'plain';
  }
}

/**
 * The head of the Recorrido (DocEscaleta): where the outline belongs with its «?», its name, the work in one sentence (a
 * double click edits the outline's paragraph in place), how many stations, groups and units the work has, how many are
 * published and the story's days.
 */
@Component({
  selector: 'vv-outline-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton, KiProgress, KiTooltip, InPlace, OutlineSentence],
  template: `
    <div class="de-head">
      <div class="de-intro">
        <p class="vv-meta de-eyebrow">
          <ki-icon class="de-eyebrow-icon" name="list-ordered" aria-hidden="true" />{{ eyebrow() }}
          <ki-tooltip [label]="outline().help" placement="bottom">
            <ki-icon-button variant="quaternary" size="xs" [label]="helpLabel()"><ki-icon name="circle-help" /></ki-icon-button>
          </ki-tooltip>
        </p>
        <h1 class="de-title">{{ name() }}</h1>
        @if (outline().premiseBlock; as block) {
          <p class="de-sum" [vvInPlace]="block"><vv-outline-sentence [segments]="outline().premise" /></p>
        } @else if (outline().premise.length) {
          <p class="de-sum"><vv-outline-sentence [segments]="outline().premise" /></p>
        }
      </div>
      <div class="de-stats">
        <div class="de-stat"><b>{{ outline().stations.length }}</b><span>{{ outline().stationType.plural }}</span></div>
        @if (outline().groupType; as groups) {
          <div class="de-stat"><b>{{ outline().groups }}</b><span>{{ groups.plural }}</span></div>
        }
        <div class="de-stat"><b>{{ outline().units }}</b><span>{{ outline().unitType.plural }}</span></div>
        <div class="de-stat de-pub">
          <span class="de-pub-row"><span>{{ publishedWord() }}</span><span class="de-pub-n">{{ ofTotal() }}</span></span>
          <ki-progress class="de-progress" [value]="outline().published" [max]="outline().units || 1" size="sm" [label]="unitsDone()" />
          @if (range(); as range) {
            <span class="de-range">{{ range }}</span>
          }
        </div>
      </div>
    </div>
  `,
})
export class OutlineHead {
  readonly outline = input.required<OutlineView>();
  private readonly copy = es.outlineViews;
  private readonly work = inject(WorkStore);
  protected readonly name = computed(() => documentName(this.work.work()?.documents, 'outline'));
  protected readonly eyebrow = computed(() => fill(this.copy.eyebrow, { name: this.name() }));
  protected readonly helpLabel = computed(() => fill(this.copy.helpLabel, { name: this.name() }));
  protected readonly publishedWord = computed(() => capitalized(this.outline().states[0] ?? ''));
  protected readonly ofTotal = computed(() => fill(this.copy.ofTotal, { n: String(this.outline().published), m: String(this.outline().units) }));
  protected readonly range = computed(() => storyRange(this.outline().from, this.outline().to));
  protected readonly unitsDone = computed(() => unitsDone(this.outline()));
}
