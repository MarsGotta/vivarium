import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ZeedPersonView, ZeedView } from '../../engine/bindings';
import { initials } from '../../rules/names';
import { type ZeedPart, zeedParagraph } from '../../rules/documents/document-views';
import { documentName } from '../../rules/documents/outline-views';
import { PARAGRAPH_HOST } from '../../state/writing/paragraph-host';
import type { NewParagraph } from '../../rules/documents/new-paragraph';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { DaysPipe } from './doc-prose';
import { InPlace } from './in-place';

/** «Añadir» of one part of the Semilla: the new paragraph it opens in place, held while it is open. */
abstract class Adds {
  protected readonly docCopy = es.docViews;
  protected readonly copy = es.zeedView;
  private readonly paragraphs = inject(PARAGRAPH_HOST);
  protected readonly pending = signal<NewParagraph | null>(null);
  protected readonly narrative = inject(OpenWorkStore).narrative;
  protected readonly free = es.freeZeed;

  protected open(part: ZeedPart, zeed: ZeedView, title: string): void {
    if (this.paragraphs.editable() && !this.pending()) this.pending.set(zeedParagraph(part, zeed, title, this.narrative()));
  }

  protected closed(): void {
    this.pending.set(null);
  }
}

/** The work in one sentence, its roots drawn as mentions; «Añadir» when the text has none. */
@Component({
  selector: 'vv-zeed-premise',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DaysPipe, InPlace],
  template: `
    @if (zeed().premise.length) {
      <p class="ds-log" data-line [vvInPlace]="zeed().premiseBlock ?? ''">@for (segment of zeed().premise; track $index) {@if (segment.root) {<span class="vv-mention">{{ segment.text | vvDays }}</span>} @else {<ng-container>{{ segment.text | vvDays }}</ng-container>}}</p>
    } @else if (pending(); as fresh) {
      <div class="ds-log" data-line [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="closed()"></div>
    } @else {
      <ki-button class="add" variant="quaternary" size="xs" [attr.aria-label]="narrative() ? copy.addPremise : free.addPremise" (click)="open('premise', zeed(), title())"><ki-icon slot="start" name="plus" />{{ docCopy.add }}</ki-button>
    }
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedPremise extends Adds {
  readonly zeed = input.required<ZeedView>();
  readonly title = input('');
}

/** «La pregunta de la temporada», with where it is answered; «Añadir» when the text asks none. */
@Component({
  selector: 'vv-zeed-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DaysPipe, InPlace],
  template: `
    @if (zeed().question; as question) {
      <div class="ds-q" [vvInPlace]="question.blockId">
        <span class="vv-eyebrow">{{ narrative() ? copy.question : free.takeaway }}</span>
        <b>{{ question.text | vvDays }}</b>
        @if (question.answered; as answered) {
          <span class="vv-meta answered">{{ answered | vvDays }}</span>
        }
      </div>
    } @else {
      <div class="ds-q">
        <span class="vv-eyebrow">{{ narrative() ? copy.question : free.takeaway }}</span>
        @if (pending(); as fresh) {
          <div data-line [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="closed()"></div>
        } @else {
          <ki-button class="add" variant="quaternary" size="xs" [attr.aria-label]="narrative() ? copy.addQuestion : free.addTakeaway" (click)="open('question', zeed(), '')"><ki-icon slot="start" name="plus" />{{ docCopy.add }}</ki-button>
        }
      </div>
    }
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedQuestion extends Adds {
  readonly zeed = input.required<ZeedView>();
}

/** One of the people the work follows: who they are, what they want and what they fear, in the tone of their thread. */
@Component({
  selector: 'vv-zeed-person',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DaysPipe, InPlace],
  template: `
    <article class="ds-pj" [attr.data-h]="person().thread" [vvInPlace]="person().blockId">
      @if (narrative()) { <span class="vv-ini" data-size="lg" aria-hidden="true">{{ initials() }}</span> }
      <div class="pj-text">
        <h3>{{ person().name }}@if (person().role; as role) {<span>{{ role | vvDays }}</span>}</h3>
        <dl>
          @for (saying of sayings(); track $index) {
            <dt>{{ saying.label }}</dt><dd>{{ saying.text | vvDays }}</dd>
          }
        </dl>
      </div>
    </article>
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedPerson {
  readonly person = input.required<ZeedPersonView>();
  protected readonly narrative = inject(OpenWorkStore).narrative;
  /** What someone wants and fears; of a reader, what they already know comes first. */
  protected readonly sayings = computed(() => {
    const { wants, fears } = this.person();
    return (this.narrative() ? [wants, fears] : [fears, wants]).filter((saying) => saying !== null);
  });
  protected readonly initials = computed(() => initials(this.person().name));
}

/** The people the work follows, two of them face to face; «Añadir» opens a new one in place. */
@Component({
  selector: 'vv-zeed-people',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DaysPipe, InPlace, ZeedPerson],
  template: `
    <div class="ds-sec">
      <h2 class="vv-doc-h2">{{ narrative() ? (zeed().peopleHeading ?? copy.people) : free.audience }}</h2>
      @if (!zeed().people.length || !narrative()) {
        <span class="sec-add"><ki-button variant="quaternary" size="xs" [attr.aria-label]="narrative() ? copy.addPerson : free.addReader" (click)="open('person', zeed(), '')"><ki-icon slot="start" name="plus" />{{ docCopy.add }}</ki-button></span>
      }
    </div>
    @if (zeed().people.length || pending()) {
      <div class="ds-duo" [class.pair]="pair()">
        @for (person of zeed().people; track person.blockId; let first = $first) {
          @if (pair() && !first) {
            @if (zeed().swap; as swap) {
              <div class="ds-swap" [vvInPlace]="swap.blockId"><span class="ic" aria-hidden="true"><ki-icon name="arrow-left-right" /></span>{{ swap.text | vvDays }}</div>
            } @else {
              <div class="ds-swap" aria-hidden="true"><span class="ic"><ki-icon name="arrow-left-right" /></span></div>
            }
          }
          <vv-zeed-person [person]="person" />
        }
        @if (pending(); as fresh) {
          <article class="ds-pj new" [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="closed()"></article>
        }
      </div>
    }
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedPeople extends Adds {
  readonly zeed = input.required<ZeedView>();
  /** Two people face to face, with the sign between them, as the board draws them. */
  protected readonly pair = computed(() => this.narrative() && this.zeed().people.length === 2 && !this.pending());
}

/** «De aquí salen»: the Escaleta and the Tono, which open in the editor, and how many people the work has. */
@Component({
  selector: 'vv-zeed-leads',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    <p class="vv-meta leads">
      <ki-icon class="leads-icon" name="git-fork" aria-hidden="true" />{{ copy.leadsTo }}
      @if (zeed().links.outline; as outline) {
        <a class="vv-chip" href="" (click)="go($event, outline)"><ki-icon name="list-ordered" aria-hidden="true" />{{ outlineName() }}</a>
      }
      @if (zeed().links.tone; as tone) {
        <a class="vv-chip" href="" (click)="go($event, tone)"><ki-icon name="audio-lines" aria-hidden="true" />{{ copy.tone }}</a>
      }
      @if (people(); as people) {
        @if (zeed().links.peopleRoot; as root) {
          <a class="vv-chip" href="" (click)="goRoot($event, root)"><ki-icon [name]="zeed().links.peopleIcon ?? 'user'" aria-hidden="true" />{{ people }}</a>
        } @else {
          <span class="vv-chip"><ki-icon [name]="zeed().links.peopleIcon ?? 'user'" aria-hidden="true" />{{ people }}</span>
        }
      }
      @if (roots(); as count) {
        <a class="vv-chip" href="" (click)="goRoot($event, firstRoot())"><ki-icon name="network" aria-hidden="true" />{{ count }}</a>
      }
      @if (watches()) {
        <span class="watches">{{ copy.watches }}</span>
      }
    </p>
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedLeads {
  readonly zeed = input.required<ZeedView>();
  protected readonly copy = es.zeedView;
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  /** What the work calls its outline (P19): its kit's word or the author's. */
  protected readonly outlineName = computed(() => documentName(this.openWork.work()?.documents, 'outline'));
  protected readonly people = computed(() => {
    const links = this.zeed().links;
    return links.peopleLabel ? fill(this.copy.people_count, { n: String(links.people), label: links.peopleLabel.toLocaleLowerCase('es') }) : null;
  });

  private readonly catalogue = inject(RootCatalogueStore).catalogue;
  private readonly all = computed(() => (this.catalogue.hasValue() ? this.catalogue.value().roots : []));
  protected readonly firstRoot = computed(() => this.all()[0]?.id ?? '');
  /** «11 raíces»: what another species than a narrative leads to, where a narrative says its people. */
  protected readonly roots = computed(() => {
    const count = this.openWork.narrative() ? 0 : this.all().length;
    if (!count) return null;
    return count === 1 ? this.copy.rootOne : fill(this.copy.rootCount, { n: String(count) });
  });

  /** The line about watched decisions, when the kit watches them and the Semilla has something decided. */
  protected readonly watches = computed(() => this.zeed().links.watchesDecisions && this.zeed().decisions.some((card) => card.state.kind !== 'proposed'));

  /** The people chip opens the first of the people in the editor's place for roots, where the others are one click away. */
  protected goRoot(event: Event, rootId: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(rootId);
  }

  protected go(event: Event, documentId: string): void {
    event.preventDefault();
    void this.work.openBranch(documentId);
  }
}
