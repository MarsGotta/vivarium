import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiBadge, KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { goesOnWithCodex, stoppedBody, stoppedTitle, stoppedWhy } from '../../../rules/review/readings';
import { Engine } from '../../../engine/engine.service';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { ModelsStore } from '../../../state/team/models.store';
import { type Run, ReadingStore } from '../../../state/review/reading.store';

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
    const codex = goesOnWithCodex(stage, reader, this.models.codexConnected());
    return {
      way, codex,
      heading: stoppedTitle(reading?.label),
      body: stoppedBody(stoppedWhy(stage, reader ?? 'claude'), { kept, resetAt, codex }),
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

  protected connectCodex(): void {
    void this.engine.openSettings();
  }
}
