import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiBadge, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Model } from '../../engine/bindings';
import { clockOf } from '../../rules/time';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../../state/connections.store';
import { ModelsStore } from '../../state/models.store';
import { type Run, ReadingStore } from '../../state/reading.store';

/** What can be done about a reading that stopped. */
type Way = 'later' | 'connect' | 'whole' | 'retry';

interface Left {
  readonly id: string;
  readonly text: string;
  readonly tone: 'info' | 'neutral';
}

const WAYS: Partial<Record<Run['stage'], Way>> = { usageLimit: 'later', missing: 'connect', outdated: 'connect', signedOut: 'connect', changed: 'whole' };

/**
 * What a reading has to say (EstadosRevision): that it stopped, why and how to go on, with what it had already left; or that this
 * time the same model writes and reviews.
 */
@Component({
  selector: 'vv-reading-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiBadge, KiButton],
  templateUrl: './reading-notice.html',
  styles: `
    :host { display: contents; }
    .notice { display: flex; flex-direction: column; gap: 12px; margin: 4px 0 12px; }
    .left { display: flex; flex-wrap: wrap; gap: 6px; }
  `,
})
export class ReadingNotice {
  protected readonly copy = es.review;
  protected readonly reading = inject(ReadingStore);
  protected readonly connections = inject(ConnectionsStore);
  private readonly models = inject(ModelsStore);
  private readonly engine = inject(Engine);

  protected readonly stopped = computed(() => {
    const stopped = this.reading.stopped();
    if (!stopped) return null;
    const { stage, reading, reader, resetAt } = stopped;
    const way: Way = WAYS[stage] ?? 'retry';
    const { left, kept } = this.left(reading?.id ?? null);
    // Codex's own limit leaves no Codex to go on with.
    const codex = way === 'later' && reader !== 'codex' && this.models.codexConnected();
    return {
      way, codex,
      heading: reading ? fill(this.copy.stoppedIn, { reading: reading.label }) : this.copy.stopped,
      body: [this.why(stage, reader ?? 'claude'), this.kept(kept), codex ? '' : this.returns(resetAt)].filter(Boolean).join(' '),
      left,
    };
  });

  protected readonly same = computed(() => {
    const same = this.reading.sameModel();
    if (!same || !this.reading.active()) return null;
    const action = same.reason === 'codexOff' ? this.copy.connectCodex : same.reason === 'codexExpired' ? this.copy.reconnectCodex : null;
    return { body: fill(this.copy.sameModelBody[same.reason], { reading: same.reading.label }), action };
  });

  /** What each reading had left when it stopped: «Historia 2», «Escritura 1 · sin terminar». */
  private left(stoppedIn: string | null): { kept: number; left: readonly Left[] } {
    const rows = this.reading.rows().filter(({ comments, id }) => comments > 0 || id === stoppedIn);
    const kept = rows.reduce((total, { comments }) => total + comments, 0);
    const left = rows.map(({ id, label, comments, state }): Left => ({
      id, tone: this.reading.isStory(id) ? 'info' : 'neutral',
      text: fill(state === 'done' ? this.copy.count : this.copy.unfinished, { reading: label, count: String(comments) }),
    }));
    return { kept, left: kept ? left : [] };
  }

  private returns(at: number | null): string {
    return at === null ? '' : fill(this.copy.returns, { time: clockOf(at).time });
  }

  private why(stage: Run['stage'], reader: Model): string {
    const words = { model: es.settings.modelNames[reader], agent: es.settings.agentNames[reader] };
    switch (stage) {
      case 'usageLimit': case 'missing': case 'outdated': case 'signedOut': case 'integrityError': case 'mcpUnavailable': case 'unreadable': case 'changed':
        return fill(this.copy[stage], words);
      default: return this.copy.failed;
    }
  }

  private kept(count: number): string {
    return count === 0 ? '' : count === 1 ? this.copy.keptOne : fill(this.copy.keptMany, { count: String(count) });
  }

  protected connectCodex(): void {
    void this.engine.openSettings();
  }
}
