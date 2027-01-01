import { ChangeDetectionStrategy, Component, DestroyRef, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Engine } from '../../../engine/engine.service';
import { Thinking } from '../../../shared/thinking';
import { ChatStore } from '../../../state/team/chat.store';
import { TrayStore } from '../../../state/team/tray.store';
import { MemoryTrayEntry } from './memory-tray-entry';
import { PrepareAsk, type PrepareState } from './prepare-ask';

/** How long the row says it is asking the main window before it stops claiming anything. */
const ANSWER_MS = 8000;

/** The two things the panel offers beside the pieces, as MemoriaEquipo.dc.html and OfertaPorRevisar.dc.html draw them. */
@Component({
  selector: 'vv-memory-team',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, MemoryTrayEntry, Thinking],
  templateUrl: './memory-team.html',
  styleUrl: './memory-section.css',
  // Its two rows stand among the pieces of the panel, as far apart as any two of them.
  host: { style: 'display: contents' },
})
export class MemoryTeam {
  protected readonly tray = inject(TrayStore);
  protected readonly chat = inject(ChatStore);
  private readonly engine = inject(Engine);
  private readonly destroy = inject(DestroyRef);
  /** In Ajustes, which is another window with no work: pressing asks the main window to prepare the team in its open work. */
  readonly remote = input(false);
  /** What the main window said when it was asked, while this window waits for it. */
  private readonly asked = signal<PrepareState>(null);
  private readonly exchange = new PrepareAsk(
    { listen: (handler) => this.engine.onPrepareTeamAnswer(handler), ask: () => this.engine.askToPrepareTeam() },
    (state) => this.asked.set(state),
    ANSWER_MS,
  );
  protected readonly running = computed(() => (this.remote() ? this.asked() === 'asking' : this.tray.preparation() === 'running'));
  /** The line under the row once the main window has answered. */
  protected readonly answer = computed(() => {
    const said = this.asked();
    return this.remote() && said !== null && said !== 'asking' ? said : null;
  });
  protected readonly team = es.team;
  protected readonly waiting = computed(() => this.tray.count() > 0);

  constructor() {
    this.destroy.onDestroy(() => this.exchange.close());
    // The conversation that prepares the team ends: what it proposed is in the tray, unless its turn never got an
    // answer (a refused launch, a failure), which the row says instead of claiming the team proposed nothing. One
    // she stopped leaves the row as it was.
    effect(() => {
      // The engine says that the reply has started before its conversation is here: while they are being read, nothing has ended.
      const answering = this.chat.running() || this.chat.busy() || this.chat.loading();
      if (untracked(this.tray.preparation) === 'running' && !answering) {
        const id = this.chat.preparing();
        const stage = this.chat.rows().find((row) => row.id === id)?.turns.at(-1)?.stage;
        this.tray.preparation.set(stage === 'done' ? 'done' : stage === 'stopped' ? 'idle' : 'failed');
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

  /** Asks the main window and waits for its answer. A window that is slow to answer leaves the row as it was, saying nothing; what it answers later is told as it is. */
  private async askMain(): Promise<void> {
    await this.exchange.start();
  }
}
