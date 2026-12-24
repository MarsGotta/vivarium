import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiProgress, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PlaceKind } from '../../engine/bindings';
import { ConnectionsStore } from '../../state/connections.store';
import { ConsistencyStore } from '../../state/consistency.store';
import { ChatStore } from '../../state/chat.store';
import { DictationStore } from '../../state/dictation.store';
import { ListenStore } from '../../state/listen.store';
import { DraftStore } from '../../state/draft.store';
import { ModelsStore } from '../../state/models.store';
import { ReviewStore } from '../../state/review.store';
import { SpellingStore } from '../../state/spelling.store';
import { WorkStore } from '../../state/work.store';
import { ProjectHealth } from '../metrics';

/** The status bar shows the save state and the current workspace activity. */
@Component({
  selector: 'vv-status-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiProgress, KiStatus, NgTemplateOutlet, ProjectHealth],
  templateUrl: './status-bar.html',
  styleUrl: './status-bar.css',
  host: {
    '(document:keydown.escape)': 'dictation.dismiss()',
    '(document:pointerdown)': 'closeNoticeOutside($event)',
  },
})
export class StatusBar {
  readonly openRoot = output<string>();
  readonly openPlace = output<{ kind: PlaceKind; id: string }>();
  readonly closingCycle = input(false);
  readonly closeReady = input(false);
  private readonly models = inject(ModelsStore);
  protected readonly closeReadyText = computed(() => fill(es.cycleClose.ready, this.models.namesFor('close')));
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
      case 'otherLanguage': return fill(this.dictationCopy.otherLanguage, { language: this.languageName() });
      default: return '';
    }
  });
  private languageName(): string {
    const code = this.dictation.otherLanguage() ?? '';
    return (this.dictationCopy.languages as Readonly<Record<string, string>>)[code] ?? code;
  }
  private readonly spelling = inject(SpellingStore);
  /** Spelling shows only for the part that is open: no other place of the work keeps a count in the bar. */
  protected readonly spellingStatus = computed(() =>
    this.store.current()?.publishable && !this.store.roots.active() && !this.store.reading() ? this.spelling.status() : null,
  );
  private readonly listen = inject(ListenStore);
  protected readonly consistency = inject(ConsistencyStore);
  protected readonly chat = inject(ChatStore);
  protected readonly chatBusy = computed(() => fill(es.chat.busy, { model: es.settings.modelNames[this.chat.model()] }));
  protected readonly draftRunning = computed(() => fill(es.drafts.running, { model: es.settings.modelNames[this.drafts.model()] }));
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
