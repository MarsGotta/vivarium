import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ParagraphProposal, ToneHeadView, ToneView, ViewDocument } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { initials } from '../../rules/names';
import { bareExample } from '../../rules/documents/tone-guide';
import { ConnectionsStore } from '../../state/team/connections.store';
import { ViewMarksStore } from '../../state/team/view-marks.store';
import { EngineWritesStore } from '../../state/writing/engine-writes.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { InPlace } from './in-place';
import { Waits } from '../../shared/waits';
import { Thinking } from '../../shared/thinking';

/** How many heads the section shows until the author asks to see them all. */
const SHOWN = 4;

/**
 * One head that tells the work (DocTono): its initials in the tone of its thread, its name, how its paragraph says it
 * narrates and its example in quotes. A head with no example offers «Proponer un ejemplo»: the AI writes one paragraph to go
 * after the head's, and the card shows its exact text with «Aceptar» and «Descartar». Nothing is written until she accepts.
 */
@Component({
  selector: 'vv-tone-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, InPlace, Thinking, Waits],
  template: `
    <article class="dn-head" [attr.data-h]="head().thread" [vvInPlace]="head().blockId">
      <h3><span class="vv-ini" aria-hidden="true">{{ initials() }}</span>{{ head().name }}</h3>
      @if (head().lines.length) {
        <ul>
          @for (line of head().lines; track $index) {
            <li><ki-icon name="check" aria-hidden="true" />{{ line }}</li>
          }
        </ul>
      }
      @if (head().example; as example) {
        <p class="dn-ej" [vvInPlace]="head().exampleBlock ?? ''">{{ quoted(example) }}</p>
      } @else if (proposal(); as proposed) {
        <div class="dn-ask" role="group" [attr.aria-label]="copy.proposed">
          <span class="vv-meta">{{ copy.proposed }}</span>
          <p class="dn-ej" data-prop>{{ proposed.text }}</p>
          @if (proposed.stale) {
            <p class="vv-meta" role="status">{{ copy.stale }}</p>
          }
          <span class="acts">
            @if (!proposed.stale) {
              <ki-button variant="secondary" size="xs" [waits]="busy()" (click)="accept.emit(proposed)">{{ copy.accept }}</ki-button>
            }
            <ki-button variant="quaternary" size="xs" [waits]="busy()" (click)="dismiss.emit(proposed)">{{ copy.dismiss }}</ki-button>
          </span>
        </div>
      } @else if (running()) {
        <div class="dn-ask"><vv-thinking line stoppable [says]="copy.proposing" (stopped)="stop.emit()" /></div>
      } @else {
        <div class="dn-ask">
          <ki-button variant="quaternary" size="xs" [disabled]="!connected()" [waits]="busy()" [attr.title]="connected() ? null : needsAi" (click)="propose.emit()">
            <ki-icon slot="start" name="sparkles" />{{ copy.propose }}
          </ki-button>
          <span class="vv-meta">{{ copy.proposeNote }}</span>
        </div>
      }
    </article>
  `,
  styles: `:host { display: contents; }`,
})
export class ToneHead {
  readonly head = input.required<ToneHeadView>();
  /** The example the AI proposed for this head, waiting for the author. */
  readonly proposal = input<ParagraphProposal | null>(null);
  /** Whether the AI is writing this head's example. */
  readonly running = input(false);
  readonly busy = input(false);
  readonly connected = input(false);
  readonly propose = output<void>();
  readonly stop = output<void>();
  readonly accept = output<ParagraphProposal>();
  readonly dismiss = output<ParagraphProposal>();
  protected readonly copy = es.toneView;
  protected readonly needsAi = es.branchMenu.needsAi;
  protected readonly initials = computed(() => initials(this.head().fullName));

  protected quoted(text: string): string {
    return bareExample(text);
  }
}

/**
 * «Cómo narra cada cabeza»: one card per head that tells the work, the first four until «Ver las N». The examples the AI
 * proposed wait here with the other paragraphs it proposed for the Tono, told apart by their kind; «Preparar para la vista»
 * shows only its marks.
 */
@Component({
  selector: 'vv-tone-heads',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, ToneHead],
  template: `
    @if (tone().heads.length) {
      <div class="dn-sec">
        <h2 class="vv-doc-h2">{{ copy.heads }} <span class="vv-meta">{{ copy.headsHint }}</span></h2>
        @if (tone().heads.length > shownCount) {
          <span class="sec-end"><ki-button variant="quaternary" size="xs" (click)="all.set(!all())">{{ all() ? copy.seeFewer : seeAll() }}</ki-button></span>
        }
      </div>
      <div class="dn-heads">
        @for (head of shown(); track head.blockId) {
          <vv-tone-head [head]="head" [proposal]="proposalOf(head)" [running]="running() === head.place" [busy]="busy() || running() !== null" [connected]="connected()"
            (propose)="propose(head)" (stop)="stop()" (accept)="accept($event)" (dismiss)="dismiss($event)" />
        }
      </div>
      @if (note()) {
        <p class="vv-meta failed" role="status">{{ note() }}</p>
      }
    }
  `,
  styles: `:host { display: contents; }`,
})
export class ToneHeads {
  readonly workId = input.required<string>();
  readonly documentId = input.required<string>();
  readonly tone = input.required<ToneView>();
  protected readonly copy = es.toneView;
  protected readonly shownCount = SHOWN;
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly marks = inject(ViewMarksStore);
  private readonly session = inject(EditorSessionStore);
  protected readonly connected = inject(ConnectionsStore).anyConnected;
  protected readonly all = signal(false);
  protected readonly proposals = signal<readonly ParagraphProposal[]>([]);
  /** The place of the head whose example the AI is writing. */
  protected readonly running = signal<number | null>(null);
  protected readonly busy = signal(false);
  protected readonly note = signal('');
  protected readonly shown = computed(() => (this.all() ? this.tone().heads : this.tone().heads.slice(0, SHOWN)));
  protected readonly seeAll = computed(() => fill(this.copy.seeAll, { n: String(this.tone().heads.length) }));
  private readonly document = computed((): ViewDocument => ({ kind: 'work', workId: this.workId(), id: this.documentId() }));

  constructor() {
    // What waits is read again each time the Tono is read: a save may put a proposal out of date.
    effect(() => {
      this.tone();
      untracked(() => void this.refresh());
    });
  }

  protected proposalOf(head: ToneHeadView): ParagraphProposal | null {
    return this.proposals().find((proposal) => proposal.block === head.place) ?? null;
  }

  private async refresh(): Promise<void> {
    try {
      const all = await this.engine.paragraphProposals(this.document());
      this.proposals.set(all.filter((proposal) => proposal.kind === 'example'));
    } catch {
      this.proposals.set([]);
      this.note.set(es.viewMarks.unreadable);
    }
  }

  /** «Proponer un ejemplo»: what is typed is saved first, so that the AI reads the Tono as it stands. */
  protected async propose(head: ToneHeadView): Promise<void> {
    if (this.running() !== null || !this.connected()) return;
    this.running.set(head.place);
    this.note.set('');
    try {
      await this.session.flushPending();
      const outcome = await this.marks.example(this.document(), head.place);
      await this.refresh();
      if (outcome.stage === 'done' && !this.proposalOf(head)) this.note.set(this.copy.noExample);
      else if (outcome.stage !== 'done' && outcome.stage !== 'cancelled') this.note.set(this.copy.failed);
    } catch {
      this.note.set(this.copy.failed);
    }
    this.running.set(null);
  }

  protected async stop(): Promise<void> {
    await this.marks.stop();
  }

  protected async accept(proposal: ParagraphProposal): Promise<void> {
    await this.decide(() => this.writes.changeSavedPart(this.documentId(), () => this.marks.accept(this.document(), proposal.id)));
  }

  protected async dismiss(proposal: ParagraphProposal): Promise<void> {
    await this.decide(async () => {
      await this.marks.dismiss(this.document(), proposal.id);
      return true;
    });
  }

  private async decide(change: () => Promise<boolean>): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.note.set('');
    try {
      if (!(await change())) this.note.set(this.copy.failed);
    } catch {
      this.note.set(this.copy.failed);
    }
    await this.refresh();
    this.busy.set(false);
  }
}
