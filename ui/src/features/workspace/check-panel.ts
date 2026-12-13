import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiBadge, KiButton, KiIcon, KiIconButton, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { fixLabel, normLine } from '../../rules/norm';
import { ConsistencyStore } from '../../state/consistency.store';
import { CopyeditStore } from '../../state/copyedit.store';
import { ConsistencyFinding } from './consistency-finding';
import { CopyeditPhase } from './copyedit-phase';
import { SameModelNotice } from './same-model-notice';
import { CraftCard } from './craft-card';
import { RetiredCards } from './retired-cards';
import { StoryWarningCards } from './story-warning-cards';
import { UnknownNameCards } from './unknown-name-cards';
import { StoryWarnings } from '../story';
import { PresenceCheck } from '../presence';
import type { PresenceScope } from '../../engine/bindings';
import { NormStore } from '../../state/norm.store';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-check-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, KiIconButton, KiProgress, ConsistencyFinding, CopyeditPhase, CraftCard, PresenceCheck, SameModelNotice, RetiredCards, StoryWarningCards, StoryWarnings, UnknownNameCards],
  templateUrl: './check-panel.html',
  styleUrl: './check-panel.css',
})
export class CheckPanel {
  protected readonly copy = es.norm;
  protected readonly consistencyCopy = es.consistency;
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly norm = inject(NormStore);
  protected readonly copyedit = inject(CopyeditStore);
  private readonly store = inject(WorkStore);
  private readonly spelling = inject(SpellingStore);

  readonly publish = output<void>();

  protected readonly count = this.norm.count;
  protected readonly line = computed(() => (this.norm.stale() ? es.norm.stale : normLine(this.norm.slips())));
  protected readonly fixText = computed(() => fixLabel(this.count()));

  protected readonly countLine = computed(() => fill(this.copy.count, { n: String(this.count() + this.copyedit.count()) }));
  protected readonly publishable = computed(() => this.store.current()?.publishable === true);

  /** Marking as published is offered only on a part that is not published yet. */
  protected readonly markable = computed(() => this.publishable() && this.store.current()?.status !== 'published');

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
  protected readonly voiceCount = computed(() => fill(this.copy.voiceCount, {
    n: String((this.store.commentCards() ?? []).filter(({ comment, ranges }) => comment.label === 'voz' && comment.status === 'open' && ranges.length).length),
  }));
  protected readonly spellingLine = computed(() => {
    const pending = this.spelling.pending();
    if (pending === 0) return null;
    return pending === 1 ? this.copy.spellingOne : fill(this.copy.spellingMany, { n: String(pending) });
  });
  protected readonly craft = this.norm.craft;
  /** The part in the editor: the AI check of who is present in its scenes, on demand. */
  protected readonly presenceScope = computed<PresenceScope | null>(() => {
    const id = this.store.current()?.id;
    return id ? { kind: 'part', branch: id } : null;
  });
  protected readonly continuityCount = computed(() => fill(this.consistencyCopy.count, { n: String(this.findings().length) }));
  /** The badges at the panel's foot: continuity (when found), norm and voice; none while the check is stale. */
  protected readonly summary = computed(() => {
    if (this.norm.stale()) return [];
    const continuity = this.findings().length ? [{ text: this.continuityCount(), tone: 'info' as const }] : [];
    return [...continuity, { text: this.countLine(), tone: 'neutral' as const }, { text: this.voiceCount(), tone: 'neutral' as const }];
  });
  /** The third phase is on offer once the part can be published and the check is fresh. */
  protected readonly copyeditShown = computed(() => this.publishable() && !this.norm.stale());
  protected readonly consistencyNotice = computed(() => {
    const run = this.consistency.result();
    if (run?.stage === 'integrityError') return this.consistencyCopy.integrity;
    if (run?.stage === 'cancelled') return this.consistencyCopy.cancelled;
    if (run?.stage === 'done' || this.consistency.busy() || !run || run.stage === 'missing') return null;
    return this.consistencyCopy.failed;
  });

  /** "Ir a la falta": brings the first marked misspelling into view. */
  protected goToSpelling(): void {
    document.querySelector('main .vv-spell')?.scrollIntoView({ block: 'center' });
  }

  protected fix(): void {
    void this.norm.fix();
  }

  protected close(): void {
    this.norm.close();
  }

  protected markPublished(): void {
    this.publish.emit();
  }
}
