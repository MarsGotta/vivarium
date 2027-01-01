import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, effect, inject, input, linkedSignal, resource, signal, untracked } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Discoveries, WhoKnows } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type Glance, READER, type Row, type Whose, groupLine, nameOf, partLabel, row as rowOf } from '../../../rules/story/discoveries';
import { planned } from '../../../rules/story/discoveries-panel';
import { answeredBy, lookingAs, placedSaid, summariesOf } from '../../../rules/story/discoveries-act';
import { ChatStore } from '../../../state/team/chat.store';
import { DiscoveriesStore } from '../../../state/story/discoveries.store';
import { FoundStore } from '../../../state/story/found.store';
import { ViewMemory } from '../../../state/shell/view-memory';
import { NewRootStore } from '../../../state/roots/new-root.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { WorkStore } from '../../../state/writing/work.store';
import { type Notice, type NoticeAction, Notices } from '../../../state/base/notices.store';
import { Wait } from '../../../shared/wait';
import { DiscoveryAdd } from './add';
import { KnowledgeNotes } from './knowledge-notes';
import { DiscoveryMoments } from './moments';
import { DiscoveryPanel } from './panel';
import { DiscoveryParts } from './parts-menu';
import { DiscoveryPath } from './path';
import { type Act, type Dropped, type Go, type Save, type Selection, type Written, about, ofRow, opening } from './selection';
import { Segments, type Segment } from '../../../shared/segments';

type Mode = 'moments' | 'path';

/** A dropped moment that could fall in several parts, until she says in which. */
interface Asking {
  readonly moved: Moved;
  readonly title: string;
  readonly parts: readonly { part: number; label: string }[];
  readonly x: number;
  readonly y: number;
}

type Moved = Pick<Row, 'secret' | 'who' | 'know'>;

interface Page {
  readonly read: Discoveries;
  readonly table: WhoKnows;
  /** Whether she last looked at it as «Recorrido». */
  readonly route: boolean;
  /** What the work's outline says of each part. */
  readonly summaries: ReadonlyMap<string, string>;
}

/** Where she stood in the view, kept for when she comes back with ⌘[. */
interface Stood {
  readonly whose: Whose;
  readonly selection: Selection;
}

/**
 * Raíces › Descubrimientos: in which part each person finds something out, as moments by when they happen or along the work's
 * first level. Everything comes from «Quién lo sabe» of each root, and a change here changes that root.
 */
@Component({
  selector: 'vv-who-knows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryAdd, DiscoveryMoments, DiscoveryPanel, DiscoveryParts, DiscoveryPath, KiButton, KiEmptyState, KiIcon, KnowledgeNotes, Segments, Wait],
  templateUrl: './knowledge.html',
  styleUrl: './knowledge.css',
  host: { '(keydown)': 'keys($event)' },
})
export class WorkKnowledge {
  readonly workId = input.required<string>();
  private readonly engine = inject(Engine);
  private readonly memory = inject(ViewMemory);
  private readonly work = inject(WorkStore);
  private readonly form = inject(NewRootStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly chat = inject(ChatStore);
  private readonly found = inject(FoundStore);
  private readonly learned = inject(DiscoveriesStore);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly copy = copy;
  protected readonly modes: readonly Segment<Mode>[] = [{ value: 'moments', label: copy.moments }, { value: 'path', label: copy.path }];
  protected readonly empty = es.whoKnows;
  private readonly stood = this.memory.recall<Stood>('whoKnows');
  /** The way of looking she picked since the work was opened; until then, the one the work remembers. */
  private readonly picked = linkedSignal<string, Mode | null>({ source: () => this.workId(), computation: () => null });
  protected readonly asking = signal<Asking | null>(null);
  protected readonly written = signal<Written | null>(null);
  protected readonly whose = signal<Whose>(this.stood?.whose ?? null);
  protected readonly selection = signal<Selection>(this.stood?.selection ?? null);
  protected readonly view = resource({
    params: () => this.workId(),
    loader: ({ params }) => this.load(params),
  });
  /** The page as last read: a change keeps it on screen while it is read again. */
  protected readonly page = linkedSignal<Page | undefined, Page | null>({
    source: () => (this.view.hasValue() ? this.view.value() : undefined),
    computation: (found, before) => found ?? before?.value ?? null,
  });
  protected readonly mode = computed<Mode>(() => this.picked() ?? (this.page()?.route ? 'path' : 'moments'));
  protected readonly failed = computed(() => this.view.error() !== undefined);
  private readonly notices = inject(Notices);
  /** The notice of the last change, which goes with this view: what it offers is the view's. */
  private told: Notice | null = null;
  protected readonly unsaved = signal<string | null>(null);
  private readonly undo = signal<string | null>(null);

  protected readonly chips = computed(() => {
    const read = this.page()?.read;
    if (!read || read.readerOnly) return [];
    return [
      { id: null, name: copy.everyone },
      { id: READER, name: copy.reader },
      ...read.people.map((person) => ({ id: person.id, name: nameOf(read, person.id) })),
    ];
  });
  protected readonly secrets = computed(() => {
    const page = this.page();
    if (!page) return [];
    const found = new Map(page.table.secrets.map((one) => [one.id, one.name]));
    for (const one of page.read.secrets) found.set(one.id, one.name);
    return [...found].map(([id, name]) => ({ id, name }));
  });
  /** The row the panel is open on. */
  protected readonly chosenRow = computed(() => {
    const [selection, read] = [this.selection(), this.page()?.read];
    if (!read || !selection || selection.kind === 'add') return null;
    if (selection.glance) return selection.glance;
    const found = read.moments.find(
      (moment) =>
        read.secrets[moment.secret]?.id === selection.secret &&
        (selection.kind === 'history' ? !moment.pending : moment.pending && moment.who.includes(selection.who)),
    );
    return found ? rowOf(read, found).key : null;
  });
  protected readonly chosenSecret = computed(() => {
    const selection = this.selection();
    return selection && selection.kind !== 'add' ? selection.secret : null;
  });

  constructor() {
    inject(DestroyRef).onDestroy(() => this.notices.drop(this.told));
    // Asked for from «Preparar», with no old note to show: the view opens and the request is spent.
    if (this.work.knowledgeRequest() === '') this.work.knowledgeTaken();
    // The first time, the panel opens on the first thing there is, so that the list and the panel agree.
    const first = effect(() => {
      const page = this.page();
      if (!page) return;
      first.destroy();
      untracked(() => {
        const asked = this.found.asked();
        this.found.asked.set(null);
        if (asked) this.select({ kind: 'history', secret: asked });
        else if (!this.stood) this.select(opening(page.read, page.route));
      });
    });
  }

  private async load(work: string): Promise<Page> {
    const [read, table, outline, views] = await Promise.all([
      this.engine.discoveries(work),
      this.engine.whoKnows(work, null, true),
      this.engine.documentView(work, 'outline.md').catch(() => null),
      this.engine.workViews(work).catch(() => null),
    ]);
    return { read, table, summaries: summariesOf(outline), route: views?.route ?? false };
  }

  /** Changing the way of looking keeps what was chosen: a moment becomes its secret's history, and back. */
  protected look(mode: Mode): void {
    this.picked.set(mode);
    void this.learned.rememberRoute(this.workId(), mode === 'path').catch(() => undefined);
    const selection = this.selection();
    const next = lookingAs(this.page()?.read, selection, mode === 'path');
    if (next !== selection) this.select(next);
  }

  protected select(selection: Selection): void {
    this.selection.set(selection);
    this.keep();
  }

  protected filter(whose: Whose): void {
    this.whose.set(whose);
    this.keep();
  }

  private keep(): void {
    this.memory.keep('whoKnows', { whose: this.whose(), selection: this.selection() } satisfies Stood);
  }

  protected add(): void {
    this.notices.drop(this.told);
    this.select({ kind: 'add' });
  }

  protected act(act: Act): void {
    if ('glance' in act) {
      void this.lookAt(act.kind, act.glance);
      return;
    }
    const { row } = act;
    const who = row.who[0] ?? READER;
    if (act.kind === 'open') this.select(ofRow(row));
    else if (act.kind === 'root') void this.work.openMentionRoot(row.secret);
    else if (act.kind === 'sentence') this.goTo(row.at);
    else if (act.kind === 'place') void this.place(row, act.part);
    else if (act.kind === 'ask') this.ask(row, act.parts, act);
    else void this.save({ secret: row.secret, change: { kind: 'remove', who }, said: fill(copy.removed, { name: this.said(who), secret: row.title }) });
  }

  private said(who: string): string {
    const read = this.page()?.read;
    return read ? nameOf(read, who) : who;
  }

  private async place(row: { secret: string; who: readonly string[]; know: Row['know'] }, at: number): Promise<void> {
    const part = this.page()?.read.parts[at];
    const who = row.who[0] ?? READER;
    if (!part) return;
    const said = placedSaid(who, row.know, this.said(who), part.label);
    await this.save({ secret: row.secret, change: { kind: 'place', who, know: row.know, part: part.id }, said });
  }

  protected drop(dropped: Dropped): void {
    const read = this.page()?.read;
    const secret = read?.secrets.find((one) => one.id === dropped.secret);
    const know = secret && planned(secret, dropped.who)?.planned?.know;
    if (!read || !know) return;
    if (dropped.column >= read.groups.length) {
      const change = { kind: 'place', who: dropped.who, know, part: null } as const;
      void this.save({ secret: dropped.secret, change, said: copy.undecidedToast });
    } else this.dropOn(read, { secret: dropped.secret, who: [dropped.who], know }, dropped);
  }

  /** On a column with one part it goes there; with several, the list says which. */
  private dropOn(read: Discoveries, moved: Moved, dropped: Dropped): void {
    const inside = read.parts.map((_, at) => at).filter((at) => read.parts[at]?.group === dropped.column);
    const [only] = inside;
    if (inside.length === 1 && only !== undefined) void this.place(moved, only);
    else this.ask(moved, inside, dropped);
  }

  private ask(moved: Moved, parts: readonly number[], { x, y }: { x: number; y: number }): void {
    const read = this.page()?.read;
    if (!read || !parts.length) return;
    const titles = new Set(parts.map((at) => groupLine(read, at)));
    const [title] = titles;
    const choices = parts.map((part) => ({ part, label: partLabel(read, part) }));
    this.asking.set({ moved, title: titles.size === 1 ? (title ?? '') : '', parts: choices, x, y });
  }

  protected answered(part: number): void {
    const asked = this.asking();
    this.asking.set(null);
    if (asked) void this.place(asked.moved, part);
  }

  private async lookAt(kind: 'answer' | 'choose' | 'yes' | 'go', glance: Glance): Promise<void> {
    if (kind === 'go') {
      this.goTo(glance.at);
      return;
    }
    if (glance.published || kind === 'answer') await this.aside(glance);
    if (kind === 'yes') {
      await this.reached(glance);
      return;
    }
    if (kind === 'choose') this.select(about(this.page()?.read, glance.secret, glance.who, glance.key));
    // Only what was set aside changes what is read: a second reading under way would swallow the next one.
    if (glance.published || kind === 'answer') this.view.reload();
  }

  private aside({ key, fact }: { key: string; fact: string }): Promise<unknown> {
    return this.learned.setAside(this.workId(), { kind: 'question', key, fact });
  }

  private async reached(glance: Glance): Promise<void> {
    const part = this.page()?.read.parts[glance.at]?.id;
    if (!part) return;
    const change = { kind: 'reached', who: glance.who, know: glance.know, part, quote: null, property: copy.property } as const;
    const said = fill(copy.learnsToast, { name: this.said(glance.who), part: glance.part });
    await this.save({ secret: glance.secret, change, said });
  }

  /** One change is one version of the root: it says so and can be taken back. */
  protected async save(save: Save): Promise<void> {
    const work = this.workId();
    this.notices.drop(this.told);
    this.unsaved.set(null);
    this.written.set(null);
    try {
      const read = this.page()?.read;
      for (const look of read ? answeredBy(read, save.secret, save.change) : []) await this.aside(look);
      const receipt = await this.learned.change(work, save.secret, save.change);
      this.undo.set(receipt.undo);
      this.found.reload();
      this.tell(save, receipt.written);
      if (save.change.kind === 'add') this.select({ kind: 'moment', secret: save.secret, who: save.change.who, fromHistory: false });
    } catch {
      this.unsaved.set(this.chosenRow());
      this.warn(copy.saveFailed, { label: copy.retry, run: () => void this.save(save) });
    }
    this.view.reload();
  }

  private tell(save: Save, written: boolean): void {
    const change = save.change;
    const part = written && change.kind === 'place' ? change.part : null;
    const panel = this.selection()?.kind !== 'add' && this.selection()?.kind !== undefined;
    if (part !== null && panel) this.written.set({ secret: save.secret, part });
    else if (part !== null) {
      const point = { label: copy.pointAt, run: () => void this.work.openBranch(part) };
      this.say(copy.written, point, { label: copy.notNow, run: () => undefined });
      return;
    }
    if (save.said) this.say(save.said, { label: copy.undo, run: () => void this.takeBack() });
  }

  /** What was done, with a check as the boards draw it. */
  private say(text: string, action: NoticeAction | null = null, second: NoticeAction | null = null): void {
    this.told = this.notices.say({ text, icon: 'check', action, second });
  }

  /** What could not be done carries no icon. */
  private warn(text: string, action: NoticeAction | null = null): void {
    this.told = this.notices.say({ text, action });
  }

  private async takeBack(): Promise<void> {
    const undo = this.undo();
    if (!undo) return;
    this.undo.set(null);
    this.notices.drop(this.told);
    try {
      await this.learned.takeBack(this.workId(), undo);
    } catch {
      this.warn(copy.undoFailed);
    }
    this.view.reload();
  }

  protected goTo(at: number | null): void {
    const part = at === null ? null : this.page()?.read.parts[at]?.id;
    if (part) void this.work.openBranch(part);
  }

  protected going(go: Go): void {
    if ('fine' in go) void this.aside(go.fine).then(() => this.view.reload());
    else if ('unpointed' in go) this.written.set(null);
    else if ('open' in go) void this.work.openBranch(go.open);
    else if ('part' in go) this.goTo(go.part);
    else if ('root' in go) void this.work.openMentionRoot(go.root);
    else this.chat.askAboutRoot(this.secrets().find((one) => one.id === go.ai)?.name ?? go.ai);
  }

  /** A new root to find out: the form of the type the work's secrets have. */
  protected newRoot(): void {
    if (!this.rootList.catalogue.hasValue()) return;
    const { types, roots: listed } = this.rootList.catalogue.value();
    const known = listed.find((root) => this.secrets().some((secret) => secret.id === root.id))?.typeId;
    const type = types.find((one) => one.id === known) ?? types[0];
    if (!type) return;
    void this.work.enterRoots(() => {
      this.form.prepare(type, null);
      return Promise.resolve();
    });
  }

  private move(event: KeyboardEvent, step: number): void {
    const all = [...this.host.nativeElement.querySelectorAll<HTMLElement>('[data-discovery]')];
    const at = all.indexOf(event.target as HTMLElement);
    if (at < 0) return;
    event.preventDefault();
    all[at + step]?.focus();
  }

  /** ↑ ↓ from one moment to the next, ⌘Z takes back, esc closes the panel. */
  protected keys(event: KeyboardEvent): void {
    if (event.key === 'ArrowDown') this.move(event, 1);
    else if (event.key === 'ArrowUp') this.move(event, -1);
    else if (event.key === 'Escape' && this.selection()) this.select(null);
    else if (event.key === 'z' && (event.metaKey || event.ctrlKey) && !event.shiftKey && this.undo()) {
      event.preventDefault();
      event.stopPropagation();
      void this.takeBack();
    }
  }
}
