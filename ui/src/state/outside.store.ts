import { DOCUMENT, Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { OutsideFile, OutsideNotice, OutsidePassage } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { type OutsideRow, joinedFiles, outsideRow, outsideTarget } from '../rules/outside-files';
import { WorkStore } from './work.store';

/** Where what changed outside is told: the card over the text, the line it leaves at the foot, or the list in the panel. */
type Shown = 'card' | 'line' | 'list';

/** How long after her last key the notice waits: what she is writing, anywhere in the app, is never interrupted. */
const WRITING_MS = 3000;

/** What another program changed in the text of the open line, once it is read. */
export interface OutsideDetail {
  readonly id: string;
  readonly passages: readonly OutsidePassage[] | 'reading' | 'unread';
}

/** What other programs changed in the open work (E16): it is already here, and this only tells it, once, until she closes it. */
@Injectable({ providedIn: 'root' })
export class OutsideStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly notice = signal<OutsideNotice | null>(null);
  /** When she last wrote anywhere, in milliseconds, and the notices that came meanwhile, one after another. */
  private wroteAt = 0;
  private telling: Promise<void> = Promise.resolve();
  /** She has looked at some of it: closing leaves nothing behind. */
  private looked = false;
  private readonly place = signal<Shown>('card');
  /** The line that is open, which is one at a time. */
  readonly detail = signal<OutsideDetail | null>(null);
  /** What moment it was when the notice came, in seconds since 1970. */
  readonly now = signal(0);
  readonly told = this.notice.asReadonly();
  readonly shown = computed<Shown | null>(() => (this.notice() ? this.place() : null));
  readonly rows = computed<readonly OutsideRow[]>(() => {
    const work = this.work.work();
    const notice = this.notice();
    if (!work || !notice) return [];
    const { catalogue } = this.work.roots;
    const types = catalogue.hasValue() ? catalogue.value()?.types ?? [] : [];
    return notice.files.map((file) => outsideRow(file, { nodes: work.nodes, documents: work.documents, types }));
  });

  constructor() {
    const wrote = (): void => { this.wroteAt = Date.now(); };
    for (const event of ['keydown', 'input']) inject(DOCUMENT).addEventListener(event, wrote, { capture: true, passive: true });
    this.engine.onOutsideFiles((notice) => {
      this.telling = this.telling.then(() => this.heard(notice)).catch(() => undefined);
    }).catch(() => undefined);
    const work = computed(() => this.work.work()?.id ?? null);
    effect(() => {
      const id = work();
      untracked(() => {
        if (this.notice() && this.notice()?.workId !== id) this.forget();
      });
    });
  }

  /** Resolves once she has stopped writing for a few seconds. */
  private async quiet(): Promise<void> {
    const left = (): number => this.wroteAt + WRITING_MS - Date.now();
    while (left() > 0) await new Promise((resolve) => setTimeout(resolve, left()));
  }

  private async heard(notice: OutsideNotice): Promise<void> {
    await this.quiet();
    if (this.work.work()?.id !== notice.workId) return;
    await this.work.followFolder(notice.files);
    const now = await this.engine.clockNow().catch(() => notice.at);
    if (this.work.work()?.id !== notice.workId) return;
    const files = notice.files.filter((file) => !(file.change === 'changed' && this.work.wasAskedAbout(file.id)));
    if (files.length === 0) return;
    this.now.set(now);
    this.notice.update((before) => ({ ...notice, files: joinedFiles(before?.files ?? [], files) }));
    this.detail.set(null);
    this.looked = false;
    if (this.place() === 'line') this.place.set('card');
  }

  /** The notice is closed: what is already here stays, and a line at the foot recalls it until she looks. */
  close(): void {
    this.detail.set(null);
    if (this.looked) this.seen();
    else this.place.set('line');
  }

  /** She looks at what the line at the foot recalled. */
  look(): void {
    this.looked = true;
    this.place.set('card');
  }

  /** The whole list, in the panel. */
  list(): void {
    this.looked = true;
    this.detail.set(null);
    this.place.set('list');
  }

  /** Shows under its line what became of a file, or folds it again. */
  async toggle(row: OutsideRow): Promise<void> {
    this.looked = true;
    const work = this.notice()?.workId;
    if (this.detail()?.id === row.id || !work) return this.detail.set(null);
    this.detail.set({ id: row.id, passages: row.change === 'changed' ? 'reading' : [] });
    if (row.change !== 'changed') return;
    const passages = await this.engine.outsidePassages(work, row.id).catch((): 'unread' => 'unread');
    this.detail.update((open) => (open?.id === row.id ? { ...open, passages } : open));
  }

  /** Puts back what a text said before: what the other program wrote stays in its versions. Whether it could. */
  async takeBack(row: Pick<OutsideRow, 'id' | 'place' | 'change'>): Promise<boolean> {
    const work = this.work.work()?.id;
    if (!work) return false;
    const done = await this.engine.takeBackOutside(work, row.id).then(() => true, () => false);
    if (!done) return false;
    if (row.change === 'missing') await this.work.readTree();
    if (row.place === 'root') await this.work.roots.followFolder([row.id], new Map());
    else await this.work.readOpenText(row.id);
    this.settled(row.id);
    return true;
  }

  /** The part that is not in its folder leaves the tree too. */
  async leaveOut(row: OutsideRow): Promise<boolean> {
    if (!await this.work.leaveMissing(row.id)) return false;
    this.settled(row.id);
    return true;
  }

  async reveal(row: OutsideRow): Promise<boolean> {
    const work = this.notice()?.workId;
    return work ? this.engine.revealInFinder(outsideTarget(row, work)).then(() => true, () => false) : false;
  }

  /** She has opened a new text: its line has told what it had to. */
  opened(row: OutsideRow): void {
    this.settled(row.id);
  }

  private settled(id: string): void {
    if (!this.notice()) return;
    this.looked = true;
    const files: readonly OutsideFile[] = this.notice()?.files.filter((file) => file.id !== id) ?? [];
    if (files.length === 0) return this.seen();
    if (this.detail()?.id === id) this.detail.set(null);
    this.notice.update((notice) => notice && { ...notice, files: [...files] });
  }

  private seen(): void {
    const work = this.notice()?.workId;
    this.forget();
    if (work) void this.engine.outsideSeen(work).catch(() => undefined);
  }

  private forget(): void {
    this.notice.set(null);
    this.detail.set(null);
    this.looked = false;
    this.place.set('card');
  }
}
