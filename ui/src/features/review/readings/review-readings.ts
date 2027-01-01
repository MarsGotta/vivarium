import { ChangeDetectionStrategy, Component, computed, inject, linkedSignal } from '@angular/core';
import { KiButton, KiCheckbox, KiIcon, KiProgress } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import { commentsLine, readLine, readingNames } from '../../../rules/review/review';
import { ChatStore } from '../../../state/team/chat.store';
import { CommentsStore } from '../../../state/review/comments.store';
import { ConnectionsStore } from '../../../state/team/connections.store';
import { DraftStore } from '../../../state/writing/draft.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { NormStore } from '../../../state/language/norm.store';
import { ReadingStore } from '../../../state/review/reading.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { ReadingNotice } from './reading-notice';

/**
 * «Que la lea la IA»: the readings she marks, over the part or the passage she has selected. While one is made its line says so
 * and she goes on writing; once the text has been read and is still the same, that is all it says.
 */
@Component({
  selector: 'vv-review-readings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCheckbox, KiIcon, KiProgress, ReadingNotice],
  templateUrl: './review-readings.html',
  styleUrl: './review-readings.css',
})
export class ReviewReadings {
  protected readonly copy = es.review;
  protected readonly models = es.settings.modelNames;
  protected readonly reading = inject(ReadingStore);
  protected readonly connections = inject(ConnectionsStore);
  protected readonly bridge = inject(EditorBridge);
  private readonly session = inject(EditorSessionStore);
  private readonly norm = inject(NormStore);
  private readonly comments = inject(CommentsStore);
  private readonly chat = inject(ChatStore);
  private readonly drafts = inject(DraftStore);
  protected readonly commentsLine = commentsLine;

  private readonly level = computed(() => this.session.current()?.level ?? null);
  private readonly gender = computed(() => this.level()?.gender ?? 'feminine');
  protected readonly heading = computed(() => agree(this.copy.heading, this.gender()));
  protected readonly needsAi = computed(() => agree(this.copy.needsAi, this.gender()));
  protected readonly readLabel = computed(() => (this.bridge.selected() ? this.copy.readSelection
    : fill(this.copy.read, { article: agree(this.copy.article, this.gender()), noun: this.level()?.noun ?? '' })));
  /** One AI at a time: while another answers, drafts or reads elsewhere, this one waits. */
  protected readonly taken = computed(() => this.reading.busy() || this.chat.running() || this.drafts.busy());
  /** «Volver a leer» brings the readings back, until the part has been read again. */
  protected readonly again = linkedSignal<unknown, boolean>({ source: () => this.reading.lastRead()?.at, computation: () => false });
  /** «Historia y Escritura · leída hoy, 14:41 · sin comentarios»: read, and not a word has changed since. */
  protected readonly read = computed(() => {
    const last = this.reading.lastRead();
    if (!last || !this.reading.upToDate() || this.again()) return null;
    return {
      names: readingNames(last, this.reading.offered()),
      when: readLine(last, this.gender(), Date.now() / 1000),
      comments: last.readings.reduce((total, { comments }) => total + comments, 0),
    };
  });
  /** Whether the lines of the run are shown: while it goes on, and after a passage was read, which leaves no other trace. */
  protected readonly rowsShown = computed(() => this.reading.active() || (this.reading.here()?.stage === 'done' && !this.read()));

  /** Shows the comments, of one reading when it is one that was asked for. */
  protected showComments(reading: string | null): void {
    this.norm.close();
    this.comments.showTab('comentarios');
    this.comments.showResolved(false);
    this.comments.show(reading === null ? [] : [reading]);
  }
}
