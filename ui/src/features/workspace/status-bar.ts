import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { ListenStore } from '../../state/listen.store';
import { ReviewStore } from '../../state/review.store';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';
import { ProjectHealth } from '../metrics';

/** The status bar shows the save state and the current workspace activity. */
@Component({
  selector: 'vv-status-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiStatus, ProjectHealth],
  templateUrl: './status-bar.html',
  styleUrl: './status-bar.css',
})
export class StatusBar {
  readonly openRoot = output<string>();
  readonly closingCycle = input(false);
  readonly closeReady = input(false);
  protected readonly closeCopy = es.cycleClose;
  protected readonly store = inject(WorkStore);
  private readonly spelling = inject(SpellingStore);
  protected readonly spellingStatus = computed(() =>
    this.store.current() && !this.store.roots.active() && !this.store.reading() ? this.spelling.status() : null,
  );
  private readonly listen = inject(ListenStore);
  protected readonly chat = inject(ChatStore);
  protected readonly chatBusy = es.chat.busy;
  protected readonly review = inject(ReviewStore);
  private readonly playing = computed(() => {
    const session = this.listen.session();
    return session !== null && !session.paused;
  });
  protected readonly reviewCopy = es.review;
  protected readonly copy = es.statusBar;
  protected readonly activity = computed(() => this.playing() ? es.listen.speaking : this.copy.noAi);
  protected readonly reviewActivity = computed(() =>
    this.playing() && !this.review.busy() ? null : this.review.status());
}
