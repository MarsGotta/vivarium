import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { ZeedDecisionView, ZeedView } from '../../engine/bindings';
import { decisionCount, plainOf, savedDay, viewDay, zeedParagraph } from '../../rules/documents/document-views';
import { DocumentViewsStore } from '../../state/documents/document-views.store';
import { PARAGRAPH_HOST } from '../../state/writing/paragraph-host';
import type { NewParagraph } from '../../rules/documents/new-paragraph';
import { DaysPipe, DocRuns } from './doc-prose';
import { InPlace } from './in-place';
import { Waits } from '../../shared/waits';

/**
 * A proposal of the AI, dashed: «Descartar» asks first with the paragraph's exact text, and takes it out of the file only once
 * the author confirms; «Decidir» rewrites its marker as a decision made today. Both are one write through the store, which
 * the versions can undo.
 */
@Component({
  selector: 'vv-zeed-proposal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, DaysPipe, DocRuns, InPlace, Waits],
  template: `
    <article class="ds-card" data-prop [vvInPlace]="card().blockId">
      @if (card().title) {
        <h3>{{ card().title | vvDays }}</h3>
      }
      @if (card().body.length) {
        <p [vvRuns]="card().body"></p>
      }
      @if (asking(); as text) {
        <div class="ask" role="alertdialog" [attr.aria-label]="copy.discardQuestion">
          <p class="ask-q">{{ copy.discardQuestion }}</p>
          <blockquote class="ask-text">{{ text }}</blockquote>
          <p class="vv-meta">{{ copy.discardBody }}</p>
          <span class="acts">
            <ki-button variant="quaternary" size="xs" (click)="asking.set(null)">{{ copy.discardCancel }}</ki-button>
            <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="discard()">{{ copy.discardConfirm }}</ki-button>
          </span>
        </div>
      } @else {
        <footer>
          <ki-badge size="xs" tone="info">{{ zeedCopy.proposal }}</ki-badge>
          <span class="acts">
            <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="ask()">{{ copy.discard }}</ki-button>
            <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="decide()">{{ copy.decide }}</ki-button>
          </span>
        </footer>
      }
      @if (failed()) {
        <p class="vv-meta failed" role="status">{{ copy.failedAction }}</p>
      }
    </article>
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedProposal {
  readonly documentId = input.required<string>();
  readonly card = input.required<ZeedDecisionView>();
  protected readonly copy = es.docViews;
  protected readonly zeedCopy = es.zeedView;
  private readonly views = inject(DocumentViewsStore);
  private readonly paragraphs = inject(PARAGRAPH_HOST);
  /** The paragraph's exact text while «Descartar» asks: the question is about that paragraph, and ends when the card shows another. */
  protected readonly asking = linkedSignal<string, string | null>({ source: () => JSON.stringify([this.card().blockId, this.card().title, this.card().body]), computation: () => null });
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);

  protected ask(): void {
    if (!this.paragraphs.seen()()) return;
    const block = this.paragraphs.block(this.card().blockId);
    this.asking.set(block?.kind === 'paragraph' ? plainOf(block.runs) : plainOf(this.card().body));
  }

  protected decide(): Promise<void> {
    return this.act('decide');
  }

  protected discard(): Promise<void> {
    this.asking.set(null);
    return this.act('discard');
  }

  private async act(kind: 'decide' | 'discard'): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(!(await this.views.act(this.documentId(), { kind, blockId: this.card().blockId }, this.paragraphs.seen())));
    this.busy.set(false);
  }
}

/** One decision as a card: decided with its day, kept for the end with the lock, or a proposal with its two actions. */
@Component({
  selector: 'vv-zeed-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, DaysPipe, DocRuns, InPlace, ZeedProposal],
  template: `
    @switch (card().state.kind) {
      @case ('keptForEnd') {
        <article class="ds-card" data-end [vvInPlace]="card().blockId">
          <h3 class="end"><ki-icon name="lock" aria-hidden="true" />{{ copy.keptForEnd }}</h3>
          <p [vvRuns]="card().body"></p>
          <footer class="end-foot"><span class="ds-ok"><ki-icon name="check" aria-hidden="true" />{{ copy.decided }}</span>{{ copy.keptNote }}</footer>
        </article>
      }
      @case ('proposed') {
        <vv-zeed-proposal [documentId]="documentId()" [card]="card()" />
      }
      @default {
        <article class="ds-card" [vvInPlace]="card().blockId">
          @if (card().title) {
            <h3>{{ card().title | vvDays }}</h3>
          }
          @if (card().body.length) {
            <p [vvRuns]="card().body"></p>
          }
          <footer><span class="ds-ok"><ki-icon name="check" aria-hidden="true" />{{ copy.decided }}</span>@if (day(); as day) {<span>{{ '· ' + day }}</span>}</footer>
        </article>
      }
    }
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedCard {
  readonly documentId = input.required<string>();
  readonly card = input.required<ZeedDecisionView>();
  protected readonly copy = es.docViews;
  private readonly zeedCopy = es.zeedView;
  /** The day the marker says, or, when it says none, the day the file's versions first had the decision: «14 nov, del historial». */
  protected readonly day = computed(() => {
    const card = this.card();
    const state = card.state;
    if (state.kind !== 'decided') return null;
    if (state.on) return viewDay(state.on, new Date().getFullYear());
    return card.decidedInHistory === null ? null : `${savedDay(card.decidedInHistory, Date.now() / 1000)}, ${this.zeedCopy.fromHistory}`;
  });
}

/** «Lo que has decidido», with how many are decided and proposed, one card each and «Añadir» for a new decision. */
@Component({
  selector: 'vv-zeed-decisions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, InPlace, ZeedCard],
  template: `
    <div class="ds-sec">
      <h2 class="vv-doc-h2">{{ copy.decisions }} <span class="vv-meta">{{ count() }}</span></h2>
      <span class="sec-add"><ki-button variant="quaternary" size="xs" [attr.aria-label]="copy.addDecision" (click)="add()"><ki-icon slot="start" name="plus" />{{ docCopy.add }}</ki-button></span>
    </div>
    <div class="ds-dec">
      @for (card of zeed().decisions; track card.blockId + card.state.kind) {
        <vv-zeed-card [documentId]="documentId()" [card]="card" />
      }
      @if (pending(); as fresh) {
        <article class="ds-card new" [vvInPlace]="''" [vvInPlaceNew]="fresh" (closed)="pending.set(null)"></article>
      }
    </div>
  `,
  styles: `:host { display: contents; }`,
})
export class ZeedDecisions {
  readonly documentId = input.required<string>();
  readonly zeed = input.required<ZeedView>();
  protected readonly copy = es.zeedView;
  protected readonly docCopy = es.docViews;
  private readonly paragraphs = inject(PARAGRAPH_HOST);
  protected readonly pending = signal<NewParagraph | null>(null);
  protected readonly count = computed(() => decisionCount(this.zeed().decisions));

  /** «Añadir»: a new decision at the end of the section, opened in place with the marker of a decision made today. */
  protected add(): void {
    if (this.paragraphs.editable() && !this.pending()) this.pending.set(zeedParagraph('decision', this.zeed(), ''));
  }
}
