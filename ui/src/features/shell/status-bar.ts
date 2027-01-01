import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PlaceKind } from '../../engine/bindings';
import { type CopaState, copaForTone } from '../../rules/copa';
import { Copa } from '../../shared/copa';
import { ConnectionsStore } from '../../state/team/connections.store';
import { ChatStore } from '../../state/team/chat.store';
import { Notices } from '../../state/base/notices.store';
import { type DictationNotice, DictationStore } from '../../state/language/dictation.store';
import { ListenStore } from '../../state/language/listen.store';
import { DraftStore } from '../../state/writing/draft.store';
import { ModelsStore } from '../../state/team/models.store';
import { ReadingStore } from '../../state/review/reading.store';
import { ReviewStore } from '../../state/review/review.store';
import { SecondReadingStore } from '../../state/review/second-reading.store';
import { SpellingStore } from '../../state/language/spelling.store';
import { RootStore } from '../../state/roots/root.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { ProjectHealth } from '../story';
import { CloudBarButton } from '../cloud';
import { SaveState } from './save-state';

/** The status bar shows the save state and the current workspace activity. */
@Component({
  selector: 'vv-status-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CloudBarButton, Copa, KiButton, KiIcon, KiIconButton, KiStatus, NgTemplateOutlet, ProjectHealth, SaveState],
  templateUrl: './status-bar.html',
  styleUrl: './status-bar.css',
  host: {
    '(document:keydown.escape)': 'dictation.dismiss()',
    '(document:pointerdown)': 'closeNoticeOutside($event)',
  },
})
export class StatusBar {
  readonly openPlace = output<{ kind: PlaceKind; id: string }>();
  readonly closingCycle = input(false);
  readonly closeReady = input(false);
  /** The window has the bar out of sight, as in focus mode: what the dictation has to say is said over the window instead. */
  readonly unseen = input(false);
  private readonly notices = inject(Notices);
  private readonly models = inject(ModelsStore);
  protected readonly closeReadyText = computed(() => fill(es.cycleClose.ready, this.models.namesFor('close')));
  private readonly session = inject(EditorSessionStore);
  private readonly roots = inject(RootStore);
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
      case 'cut': return this.dictationCopy.cut;
      case 'otherLanguage': return fill(this.dictationCopy.otherLanguage, { language: this.languageName() });
      default: return '';
    }
  });
  constructor() {
    effect(() => {
      const notice = this.dictation.notice();
      if (notice && this.unseen()) untracked(() => this.sayOver(notice));
    });
  }

  private sayOver(notice: DictationNotice): void {
    const action = notice === 'noModel' ? { label: this.dictationCopy.missingAction, run: () => this.offerCard() } : null;
    this.notices.say({ text: this.noticeText(), action });
    this.dictation.dismiss();
  }

  private languageName(): string {
    const code = this.dictation.otherLanguage() ?? '';
    return (this.dictationCopy.languages as Readonly<Record<string, string>>)[code] ?? code;
  }
  private readonly spelling = inject(SpellingStore);
  /** Spelling shows only for the part that is open: no other place of the work keeps a count in the bar. */
  protected readonly spellingStatus = computed(() =>
    this.session.current()?.publishable && !this.roots.active() && !this.session.reading() ? this.spelling.status() : null,
  );
  private readonly listen = inject(ListenStore);
  private readonly readings = inject(ReadingStore);
  private readonly second = inject(SecondReadingStore);
  private readonly chat = inject(ChatStore);
  private readonly drafts = inject(DraftStore);
  protected readonly draftsCopy = es.drafts;
  /** The AI at work, seen from any view: what it does, and how to stop it where stopping it is one step. */
  protected readonly atWork = computed<{ text: string; stop?: () => void } | null>(() => {
    if (this.drafts.busy()) return { text: fill(es.drafts.running, { model: es.settings.modelNames[this.drafts.model()] }), stop: () => void this.drafts.stop() };
    const reading = this.readings.activity();
    if (reading) return { text: reading, stop: () => void this.readings.stop() };
    if (this.chat.running() && !this.closingCycle()) return { text: fill(es.chat.busy, { model: es.settings.modelNames[this.chat.model()] }) };
    const approving = this.second.activity();
    if (approving) return { text: approving, stop: () => void this.second.stop() };
    const answering = this.review.activity();
    return answering ? { text: answering, stop: () => void this.review.cancel() } : null;
  });
  private readonly review = inject(ReviewStore);
  private readonly playing = computed(() => {
    const session = this.listen.session();
    return session !== null && !session.paused;
  });
  protected readonly copy = es.statusBar;
  protected readonly activity = computed(() => this.playing() ? es.listen.speaking : this.copy.noAi);
  protected readonly copaForTone = copaForTone;
  /** The mark when nothing runs: at rest with a team connected, and as an outline without AI. */
  protected readonly idle = computed<CopaState>(() => (this.connections.anyConnected() ? 'rest' : 'off'));
  /** The AI when it does nothing: that a reading stopped, or that it is ready. */
  protected readonly ready = computed(() => {
    if (this.playing()) return null;
    if (this.readings.stopped()) return { text: es.review.stopped, tone: 'warning' } as const;
    if (this.connections.connected()) return { text: es.review.ready, tone: 'success' } as const;
    return this.connections.codexConnected() ? { text: es.codex.ready, tone: 'success' } as const : null;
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
