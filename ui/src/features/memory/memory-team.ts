import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { KiButton, KiProgress } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { ChatStore } from '../../state/chat.store';
import { TrayStore } from '../../state/tray.store';
import { MemoryTrayEntry } from './memory-tray-entry';

/** How long Settings waits for the main window to answer. */
const ANSWER_MS = 8000;

/** The two things the panel offers beside the pieces, as MemoriaEquipo.dc.html and OfertaPorRevisar.dc.html draw them. */
@Component({
  selector: 'vv-memory-team',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiProgress, MemoryTrayEntry],
  templateUrl: './memory-team.html',
  styleUrl: './memory-section.css',
})
export class MemoryTeam {
  protected readonly tray = inject(TrayStore);
  private readonly chat = inject(ChatStore);
  private readonly engine = inject(Engine);
  private readonly destroy = inject(DestroyRef);
  /** In Ajustes, which is another window with no work: pressing asks the main window to prepare the team in its open work. */
  readonly remote = input(false);
  /** What the main window said when it was asked, while this window waits for it. */
  private readonly asked = signal<'asking' | 'started' | 'noWork' | 'blocked' | null>(null);
  protected readonly running = computed(() => (this.remote() ? this.asked() === 'asking' : this.tray.preparation() === 'running'));
  /** The line under the row once the main window has answered. */
  protected readonly answer = computed(() => {
    const said = this.asked();
    return this.remote() && said !== null && said !== 'asking' ? said : null;
  });
  protected readonly team = es.team;
  protected readonly waiting = computed(() => this.tray.count() > 0);

  constructor() {
    // The conversation that prepares the team ends: what it proposed is in the tray.
    effect(() => {
      const answering = this.chat.running() || this.chat.busy();
      if (untracked(this.tray.preparation) === 'running' && !answering) {
        this.tray.preparation.set('done');
        void this.tray.refresh();
      }
    });
  }

  protected async prepare(): Promise<void> {
    if (this.remote()) {
      await this.askMain();
      return;
    }
    this.tray.preparation.set('running');
    if (!await this.chat.prepareTeam()) this.tray.preparation.set('idle');
  }

  /** Asks the main window and waits for its answer; a window that never answers leaves the row as it was, with a calm line. */
  private async askMain(): Promise<void> {
    this.asked.set('asking');
    let stop: (() => void) | null = null;
    const timer = setTimeout(() => this.asked.update((now) => (now === 'asking' ? 'blocked' : now)), ANSWER_MS);
    const done = () => {
      clearTimeout(timer);
      stop?.();
    };
    this.destroy.onDestroy(done);
    try {
      stop = await this.engine.onPrepareTeamAnswer((answer) => {
        this.asked.set(answer);
        done();
      });
      await this.engine.askToPrepareTeam();
    } catch {
      this.asked.set('blocked');
      done();
    }
  }
}
