import { ChangeDetectionStrategy, Component, ViewEncapsulation, computed, inject, input } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ZeedView } from '../../engine/bindings';
import { savedDay } from '../../rules/documents/document-views';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { DaysPipe } from './doc-prose';
import { DocNotes } from './doc-notes';
import { ZeedDecisions } from './zeed-decisions';
import { ZeedLeads, ZeedPeople, ZeedPremise, ZeedQuestion } from './zeed-parts';

/**
 * The Semilla's Vista, as DocSemilla draws it: the work in one sentence with its season and its title, the question of the
 * season with where it is answered, the people it follows with what they want and fear, «Lo que has decidido» with one card
 * per decision (decided, kept for the end, or proposed with «Descartar» and «Decidir»), where it leads, and «Sin clasificar». Every
 * part is the author's own paragraph: a press writes in it where it is, and what the text does not say shows empty with
 * «Añadir», never invented. Its styles are the board's, for it and the parts it is drawn with.
 */
@Component({
  selector: 'vv-doc-zeed-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  encapsulation: ViewEncapsulation.None,
  imports: [KiIcon, KiIconButton, KiTooltip, DaysPipe, DocNotes, ZeedPremise, ZeedQuestion, ZeedPeople, ZeedDecisions, ZeedLeads],
  template: `
    <p class="vv-meta bar">
      <ki-icon class="bar-icon" name="sprout" aria-hidden="true" />{{ copy.eyebrow }}
      <ki-tooltip [label]="copy.help" placement="bottom">
        <ki-icon-button variant="quaternary" size="xs" [label]="copy.helpLabel"><ki-icon name="circle-help" /></ki-icon-button>
      </ki-tooltip>
      <span class="updated">{{ updated() }}</span>
    </p>
    <section class="ds-hero" [attr.aria-label]="copy.oneLine">
      <div class="hero-text">
        @if (!narrative()) { <p class="vv-eyebrow season">{{ free.premise }}</p> }
        @if (zeed().label; as label) {
          <p class="vv-eyebrow season">{{ label | vvDays }}</p>
        }
        <h1>{{ title() | vvDays }}</h1>
        <vv-zeed-premise [zeed]="zeed()" [title]="title()" />
      </div>
      <vv-zeed-question [zeed]="zeed()" />
    </section>
    <vv-zeed-people [zeed]="zeed()" />
    <vv-zeed-decisions [documentId]="documentId()" [zeed]="zeed()" />
    <vv-zeed-leads [zeed]="zeed()" />
    <vv-doc-notes [notes]="zeed().notes" />
  `,
  styleUrl: './doc-zeed-view.css',
})
export class DocZeedView {
  /** A question to answer and protagonists are a narrative's: another species has neither. */
  protected readonly narrative = inject(OpenWorkStore).narrative;
  readonly workId = input.required<string>();
  readonly documentId = input.required<string>();
  /** What the engine read in the Semilla for its view. */
  readonly zeed = input.required<ZeedView>();
  /** When the Semilla's last saved version was made, in seconds since 1970. */
  readonly updatedAt = input(0);
  protected readonly copy = es.zeedView;
  protected readonly free = es.freeZeed;
  private readonly openWork = inject(OpenWorkStore);
  protected readonly title = computed(() => this.zeed().title ?? this.openWork.work()?.title ?? '');
  protected readonly updated = computed(() => fill(this.copy.updated, { day: savedDay(this.updatedAt(), Date.now() / 1000) }));
}
