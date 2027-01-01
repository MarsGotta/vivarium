import { ChangeDetectionStrategy, Component, booleanAttribute, computed, effect, inject, input, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { PresencePreview, PresenceProposal, PresenceScope, ReviewStage } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { PresenceCard } from './presence-card';
import { PresenceStore } from '../../../state/story/presence.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

type Phase = 'idle' | 'asking' | 'running';

/**
 * Who is present in a scene when no name says so, checked on demand with the fast model: what the check
 * will read, the run (which can be stopped) and the proposals as quiet cards the author accepts or dismisses.
 * Nothing runs by itself and nothing enters a scene without her.
 */
@Component({
  selector: 'vv-presence-check',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, PresenceCard],
  host: { '[class.framed]': 'framed() && shown()' },
  templateUrl: './presence-check.html',
  styleUrl: './presence-check.css',
})
export class PresenceCheck {
  /** What it checks: the parts where one member of a relationship is present and the other is not, or one part. */
  readonly scope = input.required<PresenceScope | null>();
  /** Drawn as a step of the check panel, with its own rule above. */
  readonly framed = input(false, { transform: booleanAttribute });
  /** A proposal was accepted: what counts who is present may have changed. */
  readonly accepted = output<void>();

  private readonly engine = inject(Engine);
  private readonly presence = inject(PresenceStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.presence;
  protected readonly phase = signal<Phase>('idle');
  protected readonly preview = signal<PresencePreview | null>(null);
  protected readonly proposals = signal<readonly PresenceProposal[]>([]);
  protected readonly note = signal('');
  private asked = 0;

  protected readonly label = computed(() => (this.scope()?.kind === 'relation' ? this.copy.checkRelation : this.copy.checkPart));
  protected readonly connected = inject(ConnectionsStore).anyConnected;
  /** Without an AI the button looks unavailable, as every AI action does (E05), and says how to connect one; pressing it still tells why. */
  protected readonly needsAi = es.branchMenu.needsAi;
  protected readonly aiTag = es.branchMenu.noAi;
  protected readonly idleTag = computed(() => (this.connected() ? '' : this.aiTag));
  protected readonly variant = computed(() => (this.connected() ? 'ghost' : 'quaternary'));
  protected readonly hoverLine = computed(() => (this.connected() ? null : this.needsAi));
  /**
   * In the check panel, with no AI connected, the step waits: its button is off and says how to connect one, as the panel's
   * other AI steps do (S32). On a relation the author still presses it and is told the same in a calm line (presence-6).
   */
  protected readonly waitsForAi = computed(() => this.framed() && !this.connected());
  /** A part with no characters in its work has nobody to look for. */
  protected readonly offered = computed(() => this.scope()?.kind === 'relation' || (this.preview()?.characters ?? 0) > 0);
  protected readonly shown = computed(() => this.scope() !== null && (this.offered() || this.proposals().length > 0));
  protected readonly relation = computed(() => this.scope()?.kind === 'relation');
  protected readonly reads = computed(() => {
    const preview = this.preview();
    if (!preview || preview.scenes === 0) return this.copy.nothingToRead;
    const scenes = preview.scenes === 1 ? this.copy.scenesOne : fill(this.copy.scenesMany, { count: String(preview.scenes) });
    const parts = preview.parts === 1 ? this.copy.partsOne : fill(this.copy.partsMany, { count: String(preview.parts) });
    return fill(this.copy.willRead, { scenes, parts });
  });
  protected readonly canStart = computed(() => (this.preview()?.scenes ?? 0) > 0);

  constructor() {
    effect(() => {
      const scope = this.scope();
      const work = this.openWork.id();
      untracked(() => {
        this.phase.set('idle');
        this.note.set('');
        this.preview.set(null);
        this.proposals.set([]);
        if (work && scope) void this.refresh(work, scope);
      });
    });
  }

  private async refresh(work: string, scope: PresenceScope): Promise<void> {
    const ticket = ++this.asked;
    try {
      const [preview, proposals] = await Promise.all([this.engine.presencePreview(work, scope), this.engine.presenceProposals(work, scope)]);
      if (ticket !== this.asked) return;
      this.preview.set(preview);
      this.proposals.set(proposals);
    } catch {
      if (ticket === this.asked) this.proposals.set([]);
    }
  }

  protected text(proposal: PresenceProposal): string {
    return fill(this.copy.proposal, { name: proposal.name, number: String(proposal.scene + 1), quote: proposal.evidence });
  }

  /** On a relation page the card says which part and scene; in Revisar the part is the place, so nothing. */
  protected where(proposal: PresenceProposal): string {
    if (!this.relation()) return '';
    return fill(this.copy.partLabel, { part: proposal.part, number: String(proposal.scene + 1) });
  }

  protected ask(): void {
    this.note.set('');
    this.phase.set('asking');
  }

  protected cancel(): void {
    this.phase.set('idle');
  }

  protected async start(): Promise<void> {
    const work = this.openWork.id();
    if (!work || this.phase() === 'running') return;
    this.phase.set('running');
    this.note.set('');
    const scope = this.scope();
    if (!scope) return;
    let stage: ReviewStage | null = null;
    try {
      stage = await this.presence.check(work, scope);
    } catch {
      this.note.set(this.copy.busy);
    }
    this.phase.set('idle');
    await this.refresh(work, scope);
    if (stage) this.note.set(this.outcome(stage));
  }

  private outcome(stage: ReviewStage): string {
    switch (stage) {
      case 'done':
        return this.proposals().length > 0 ? this.copy.found : this.copy.foundNone;
      case 'cancelled':
        return this.copy.stopped;
      case 'missing':
      case 'outdated':
      case 'signedOut':
        return this.copy.offline;
      default:
        return this.copy.failed;
    }
  }

  protected async stop(): Promise<void> {
    try {
      await this.presence.stop();
    } catch {
      // The run ends by itself; nothing else to do.
    }
  }

  protected async accept(proposal: PresenceProposal): Promise<void> {
    const work = this.openWork.id();
    if (!work) return;
    const choice = { branchId: proposal.branchId, sceneHash: proposal.sceneHash, root: proposal.root };
    try {
      const done = await this.presence.accept(work, choice);
      if (!done) {
        this.note.set(this.copy.acceptFailed);
        return;
      }
      this.note.set('');
      await this.reread(work);
      this.accepted.emit();
    } catch {
      this.note.set(this.copy.acceptFailed);
      await this.reread(work);
    }
  }

  protected async dismiss(proposal: PresenceProposal): Promise<void> {
    const work = this.openWork.id();
    if (!work) return;
    try {
      await this.presence.dismiss(work, { branchId: proposal.branchId, sceneHash: proposal.sceneHash, root: proposal.root });
      this.note.set('');
    } catch {
      this.note.set(this.copy.dismissFailed);
    }
    await this.reread(work);
  }

  private async reread(work: string): Promise<void> {
    const scope = this.scope();
    if (scope) await this.refresh(work, scope);
  }
}
