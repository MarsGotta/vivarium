import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { ConsistencyStore } from '../../state/consistency.store';
import { ChatStore } from '../../state/chat.store';
import { DictationStore } from '../../state/dictation.store';
import { ListenStore } from '../../state/listen.store';
import { DraftStore } from '../../state/draft.store';
import { ReviewStore } from '../../state/review.store';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';
import { ProjectHealth } from '../metrics';

/** The status bar shows the save state and the current workspace activity. */
@Component({
  selector: 'vv-status-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiStatus, ProjectHealth],
  templateUrl: './status-bar.html',
  styleUrl: './status-bar.css',
  host: {
    '(document:keydown.escape)': 'dictation.dismiss()',
    '(document:pointerdown)': 'closeNoticeOutside($event)',
  },
})
export class StatusBar {
  readonly openRoot = output<string>();
  readonly closingCycle = input(false);
  readonly closeReady = input(false);
  protected readonly closeCopy = es.cycleClose;
  protected readonly store = inject(WorkStore);
  protected readonly dictation = inject(DictationStore);
  private readonly connections = inject(ConnectionsStore);
  protected readonly dictationCopy = es.dictation;
  protected readonly noticeText = computed(() => {
    switch (this.dictation.notice()) {
      case 'noModel': return this.dictationCopy.missing;
      case 'denied': return this.dictationCopy.denied;
      case 'noMicrophone': return this.dictationCopy.noMicrophone;
      case 'noField': return this.dictationCopy.noField;
      case 'failed': return this.dictationCopy.failed;
      default: return '';
    }
  });
  private readonly spelling = inject(SpellingStore);
  protected readonly spellingStatus = computed(() =>
    this.store.current() && !this.store.roots.active() && !this.store.reading() ? this.spelling.status() : null,
  );
  private readonly listen = inject(ListenStore);
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly chat = inject(ChatStore);
  protected readonly chatBusy = es.chat.busy;
  protected readonly drafts = inject(DraftStore);
  protected readonly draftsCopy = es.drafts;
  protected readonly review = inject(ReviewStore);
  private readonly playing = computed(() => {
    const session = this.listen.session();
    return session !== null && !session.paused;
  });
  protected readonly reviewCopy = es.review;
  protected readonly copy = es.statusBar;
  protected readonly activity = computed(() => this.playing() ? es.listen.speaking : this.copy.noAi);
  protected readonly reviewActivity = computed(() => {
    if (this.playing() && !this.review.busy()) return null;
    const codex = this.review.connections.codexConnected() ? { text: es.codex.ready, tone: 'success' } as const : null;
    return this.review.status() ?? codex;
  });

  /** The notice offers the dictation card: the model is downloaded from the connections. */
  protected offerCard(): void {
    this.dictation.dismiss();
    this.connections.open();
  }

  protected closeNoticeOutside(event: PointerEvent): void {
    if (this.dictation.notice() && !event.composedPath().some((node) => node instanceof HTMLElement && node.classList.contains('notice'))) {
      this.dictation.dismiss();
    }
  }
}
