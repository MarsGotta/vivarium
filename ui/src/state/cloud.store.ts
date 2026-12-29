import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../copy/es';
import type { CloudAnswer, CloudDay, CloudDeletedTree, CloudStatus } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { barView } from '../rules/cloud';

/** How long catching up has to last before the bar says so. */
const SLOW_MS = 1000;
/** How often the words that say «Hace 4 minutos» are read again. */
const TICK_MS = 20_000;

export const NOTHING: CloudStatus = { state: { type: 'notConnected' }, cut: null, address: null, user: null, github: false, caughtUpAt: null, pending: 0, leftOut: [], questions: [], devices: [] };

/** «Copia en la nube» (P25) as every screen sees it: how it is, the page's lists, what arrived and what she answers. */
@Injectable({ providedIn: 'root' })
export class CloudStore {
  private readonly engine = inject(Engine);
  private readonly copy = es.cloud;
  readonly status = signal<CloudStatus>(NOTHING);
  readonly now = signal(Date.now() / 1000);
  /** Whether the page of the copy stands in the window. */
  readonly open = signal(false);
  readonly days = signal<readonly CloudDay[] | null>(null);
  readonly deleted = signal<readonly CloudDeletedTree[]>([]);
  /** What came from another device while she was here: its name and the files. */
  readonly arrived = signal<{ readonly device: string; readonly paths: readonly string[] } | null>(null);
  /** The questions she put off: they stay in the page and the bar. */
  readonly later = signal<ReadonlySet<string>>(new Set());
  readonly failed = signal(false);
  /** Connecting was refused because her folder is in iCloud: the page says so and offers to move it. */
  readonly inICloud = signal(false);
  readonly notice = signal<string | null>(null);
  /** Until when the change of space she just made has to leave the page of the copy open: she asked for a copy with it. */
  keepOpenUntil = 0;
  private noticeTimer: ReturnType<typeof setTimeout> | null = null;

  readonly connected = computed(() => this.status().state.type !== 'notConnected');
  /** The branches, as `work/branch`, where a passage waits to be decided. */
  readonly asked = computed(() => new Map(this.status().questions
    .filter((question) => question.kind !== 'deleted' && question.branchId !== null)
    .map((question) => [`${question.workId}/${question.branchId}`, question.id])));
  private readonly slow = signal(false);
  /** The status as it is told: catching up only once it takes more than a second, unless it can say how far it is or the
   * copy has never been up to date. */
  readonly told = computed((): CloudStatus => {
    const status = this.status();
    if (status.state.type !== 'catchingUp' || status.state.progress || status.caughtUpAt === null || this.slow()) return status;
    return { ...status, state: { type: 'upToDate' } };
  });
  /** What stands beside «Guardado». */
  readonly bar = computed(() => barView(this.told()));

  constructor() {
    void this.engine.onCloudChanged(() => void this.refresh()).catch(() => undefined);
    void this.engine.onCloudArrived((device, paths) => {
      this.arrived.set({ device, paths });
      void this.refresh();
    }).catch(() => undefined);
    void this.engine.onSpaceChanged(() => {
      this.forget();
      void this.refresh();
    }).catch(() => undefined);
    setInterval(() => this.now.set(Date.now() / 1000), TICK_MS);
    const catching = computed(() => this.status().state.type === 'catchingUp');
    effect((onCleanup) => {
      if (!catching()) return untracked(() => this.slow.set(false));
      const timer = setTimeout(() => this.slow.set(true), SLOW_MS);
      onCleanup(() => clearTimeout(timer));
    });
    void this.refresh();
  }

  async refresh(): Promise<void> {
    try {
      this.status.set(await this.engine.cloudStatus());
      this.now.set(Date.now() / 1000);
      if (this.open()) await this.load();
    } catch {
      // The screens keep what they had: the next event asks again.
    }
  }

  /** The lists of the page. */
  async load(): Promise<void> {
    try {
      const [days, deleted] = await Promise.all([this.engine.cloudChanges(), this.engine.cloudDeletedTrees()]);
      this.days.set(days);
      this.deleted.set(deleted);
    } catch {
      this.days.set([]);
    }
  }

  show(): void {
    this.open.set(true);
    void this.refresh();
  }

  hide(): void {
    this.open.set(false);
  }

  private forget(): void {
    this.status.set(NOTHING);
    this.inICloud.set(false);
    this.days.set(null);
    this.deleted.set([]);
    this.arrived.set(null);
    this.later.set(new Set());
  }

  say(text: string): void {
    this.notice.set(text);
    if (this.noticeTimer) clearTimeout(this.noticeTimer);
    this.noticeTimer = setTimeout(() => this.notice.set(null), 5000);
  }

  /** «Poner al día»: it goes on in the background and the events tell how. */
  async catchUp(): Promise<void> {
    await this.engine.catchUpCloud().catch(() => this.failed.set(true));
    await this.refresh();
  }

  async disconnect(): Promise<void> {
    this.failed.set(false);
    try {
      this.status.set(await this.engine.disconnectCloud());
      this.say(this.copy.disconnect_.done);
    } catch {
      this.failed.set(true);
    }
    await this.load();
  }

  async answer(id: string, answer: CloudAnswer): Promise<void> {
    this.failed.set(false);
    try {
      this.status.set(await this.engine.answerCloudQuestion(id, answer));
    } catch {
      this.failed.set(true);
      await this.refresh();
    }
  }

  /** «Deshacer» on the notice of an answer. */
  async undo(id: string): Promise<void> {
    this.failed.set(false);
    try {
      this.status.set(await this.engine.undoCloudAnswer(id));
    } catch {
      this.failed.set(true);
      await this.refresh();
    }
  }

  /** Opening a branch brings back the question put off about it. */
  bringBack(branch: string): void {
    const id = this.asked().get(branch);
    if (id === undefined || !this.later().has(id)) return;
    this.later.update((ids) => new Set([...ids].filter((other) => other !== id)));
  }

  putOff(id: string): void {
    this.later.update((ids) => new Set([...ids, id]));
  }

  async recover(folder: string, title: string): Promise<void> {
    this.failed.set(false);
    try {
      await this.engine.recoverTree(folder);
      this.say(fill(this.copy.change_.recovered, { title }));
    } catch {
      this.failed.set(true);
    }
    await this.refresh();
  }
}
