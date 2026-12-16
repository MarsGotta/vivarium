import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { ConsistencyStore } from '../../state/consistency.store';
import { CopyeditStore } from '../../state/copyedit.store';
import { CheckConsistency } from './check-consistency';
import { CheckSinIa } from './check-sin-ia';
import { CopyeditPhase } from './copyedit-phase';
import { CraftCard } from './craft-card';
import { StyleFindings } from './style-findings';
import { PresenceCheck } from '../presence';
import type { PresenceScope } from '../../engine/bindings';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-check-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiIcon, KiIconButton, CheckConsistency, CheckSinIa, CopyeditPhase, CraftCard, PresenceCheck, StyleFindings],
  templateUrl: './check-panel.html',
  styleUrl: './check-panel.css',
})
export class CheckPanel {
  protected readonly copy = es.norm;
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly norm = inject(NormStore);
  protected readonly copyedit = inject(CopyeditStore);
  private readonly store = inject(WorkStore);
  protected readonly aiConnected = inject(ConnectionsStore).anyConnected;

  protected readonly count = this.norm.count;
  protected readonly consistencyCopy = es.consistency;
  protected readonly countLine = computed(() => fill(this.copy.count, { n: String(this.count() + this.copyedit.count()) }));
  protected readonly publishable = computed(() => this.store.current()?.publishable === true);


  protected readonly findings = computed(() => {
    const found = this.consistency.found();
    const seen = new Set<string>();
    return (this.store.commentCards() ?? [])
      .filter(({ comment, ranges }) => comment.label === 'continuidad' && comment.status === 'open' && ranges.length
        && found.has(comment.id))
      .map(({ comment }) => comment)
      .filter(({ quote, root }) => {
        const key = JSON.stringify([quote, root]);
        return !seen.has(key) && !!seen.add(key);
      });
  });
  private readonly voiceOpen = computed(() =>
    (this.store.commentCards() ?? []).filter(({ comment, ranges }) => comment.label === 'voz' && comment.status === 'open' && ranges.length).length);
  protected readonly voiceCount = computed(() => fill(this.copy.voiceCount, { n: String(this.voiceOpen()) }));
  protected readonly craft = this.norm.craft;
  /** The part in the editor: the AI check of who is present in its scenes, on demand. */
  protected readonly presenceScope = computed<PresenceScope | null>(() => {
    const id = this.store.current()?.id;
    return id ? { kind: 'part', branch: id } : null;
  });
  protected readonly continuityCount = computed(() => fill(this.consistencyCopy.count, { n: String(this.findings().length) }));
  /**
   * What is still open at the panel's foot, by label: continuity, norm and voice, each only when something of it is open (no
   * «Norma 0»); none while the check is stale. The foot otherwise only says that nothing blocks: the bar has the one ink action.
   */
  protected readonly summary = computed(() => {
    if (this.norm.stale()) return [];
    const open = [
      { n: this.findings().length, text: this.continuityCount(), tone: 'info' as const },
      { n: this.count() + this.copyedit.count(), text: this.countLine(), tone: 'neutral' as const },
      { n: this.voiceOpen(), text: this.voiceCount(), tone: 'neutral' as const },
    ];
    return open.filter((badge) => badge.n > 0).map(({ text, tone }) => ({ text, tone }));
  });
  /**
   * The second phase shows on a part that can be published, when the kit has a consistency pass and the check is fresh. A pass
   * that stopped because a file changed outside Vivarium during it still says so: that change is what made the check stale.
   */
  protected readonly consistencyShown = computed(() =>
    this.publishable() && (!this.norm.stale() || this.integrityStopped()) && (this.store.work()?.reviewLenses ?? []).some((lens) => lens.consistency));
  private readonly integrityStopped = computed(() => this.consistency.result()?.stage === 'integrityError');
  /** The third phase is on offer once the part can be published and the check is fresh. */
  protected readonly copyeditShown = computed(() => this.publishable() && !this.norm.stale());

  protected close(): void {
    this.norm.close();
  }

}
