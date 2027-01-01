import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { BranchView, Comment, CommentAction, CommentCard, CommentRange, CommentReason, CommentReceipt, MentionRow, WorkView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { es } from '../../copy/es';
import { blockKey, blockOfEdit } from '../../rules/writing/blocks';
import { newUuid } from '../../rules/ids';
import { type CommentGroup, commentGroups, groupOf, openByGroup } from '../../rules/review/review';
import { EditorBridge } from '../writing/editor-bridge';
import { HeldForms, heldForm } from '../library/held-forms';
import { RootStore } from '../roots/root.store';
import { RootCatalogueStore } from '../roots/root-catalogue.store';
import { WorkStore } from '../writing/work.store';
import { EditorSessionStore, type Loaded } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** The comment she is writing on a part: its words, and the fragment with what each of its blocks said when she chose it. */
interface Note {
  readonly id: string;
  readonly quote: string;
  readonly ranges: readonly CommentRange[];
  readonly blocks: readonly string[];
  readonly text: string;
}

/** Where the fragment is in the text as it is loaded now; with no ranges when it cannot be told. */
interface Anchor {
  readonly loaded: Loaded;
  readonly stamp: number;
  readonly ranges: CommentRange[];
}

interface Draft extends Anchor {
  readonly id: string;
  readonly quote: string;
}

type ReviewResult = 'done' | 'stale' | 'failed' | 'pending';

type PanelTab = 'chat' | 'comentarios' | 'versiones' | 'preparar';

/** The comments of the open part, their cards beside its text, and the comment she is writing. */
@Injectable({ providedIn: 'root' })
export class CommentsStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly bridge = inject(EditorBridge);
  private readonly forms = inject(HeldForms);
  /** The part whose comments these are. */
  private readonly part = signal<{ work: string | null; branch: string | null }>({ work: null, branch: null });
  private readonly noteKey = computed(() => `comment/${this.part().work}/${this.part().branch}`);
  /** The comment being written on this part: it stays for when she comes back to it. */
  private readonly note = heldForm<Note | null>(() => this.noteKey(), () => {
    const { work, branch } = this.part();
    return { name: es.unsaved.where.comment, show: () => work && branch && this.work.openRequested(work, { place: { kind: 'branch', id: branch } }) };
  }, null);
  private readonly anchor = signal<Anchor | null>(null);
  private readonly front = signal<PanelTab>('chat');
  /** The tab of the panel that is in front. */
  readonly tab = this.front.asReadonly();
  /** The groups a comment can fall in: the readings of the work's kit, by their names, and the author's own (EstadosRevision). */
  readonly groups = computed(() => commentGroups(this.openWork.work()?.readings ?? []));
  /** The groups the list is narrowed to, by id; none picked shows them all. */
  readonly filter = signal<readonly string[]>([]);
  private readonly decided = signal(false);
  /** Whether the list shows the comments already decided, in place of the open ones. */
  readonly resolved = this.decided.asReadonly();
  private readonly loose = signal(false);
  /** Whether the comments whose sentence is gone are listed too. */
  readonly showDetached = this.loose.asReadonly();
  private readonly rejecting = signal<Comment | null>(null);
  /** The comment whose rejection she is being asked about. */
  readonly confirming = this.rejecting.asReadonly();
  readonly busy = signal<string | null>(null);
  readonly failure = signal<{ id: string; kind: 'stale' | 'failed' | 'pending' } | null>(null);
  /** The comment being written, while its box is open. */
  readonly draft = computed<Draft | null>(() => {
    const [note, anchor] = [this.note(), this.anchor()];
    return note && anchor ? { id: note.id, quote: note.quote, ...anchor } : null;
  }, { equal: (a, b) => a?.id === b?.id && a?.loaded === b?.loaded && a?.ranges === b?.ranges });
  /** What she has written in the box so far. */
  readonly draftText = computed(() => this.note()?.text ?? '');
  private readonly drawn = signal<CommentCard[] | null>(null);
  /** The cards of the open part, or null when no part is shown. */
  readonly cards = this.drawn.asReadonly();
  private readonly chosen = signal<string | null>(null);
  readonly active = this.chosen.asReadonly();
  /** How many times the engine has said that the comments of a part are others, by work and part. */
  private readonly updates = signal<ReadonlyMap<string, number>>(new Map());
  readonly openCount = computed(() => this.filtered().filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length);
  /** The groups that have some comment, open or not. */
  readonly present = computed(() => this.groups().filter((group) => this.cards()?.some(({ comment }) => this.group(comment) === group)));
  private readonly filtered = computed(() =>
    (this.cards() ?? []).filter(({ comment }) => this.filter().length === 0 || this.filter().includes(this.group(comment)?.id ?? '')));
  /** How many comments each group has in the list now: the open ones, or the decided ones, as the list shows. */
  readonly counts = computed(() => {
    const counts = new Map<string, number>(this.groups().map(({ id }) => [id, 0]));
    for (const { comment, ranges } of this.cards() ?? []) {
      const id = this.group(comment)?.id;
      const shown = this.resolved() ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0;
      if (id && shown) counts.set(id, (counts.get(id) ?? 0) + 1);
    }
    return counts;
  });
  /** The part whose versions were asked for: a panel made again beside it keeps them. */
  private versionsOf = '';

  showTab(tab: PanelTab): void {
    this.front.set(tab);
  }

  showResolved(resolved: boolean): void {
    this.decided.set(resolved);
  }

  toggleDetached(): void {
    this.loose.update((shown) => !shown);
  }

  /** Asks her whether to reject the comment; none takes the question back. */
  askToReject(comment: Comment | null): void {
    this.rejecting.set(comment);
  }

  private openPart(): string {
    return `${this.openWork.id()}/${this.session.current()?.id}`;
  }

  /** The versions of the open part take the panel. Whoever asks for them shows it when it was folded. */
  showVersions(): void {
    this.versionsOf = this.openPart();
    this.front.set('versiones');
  }

  /** The versions are those of one part: another one, or another work, gives the panel back to the chat. */
  leaveVersions(): void {
    if (this.tab() === 'versiones' && this.versionsOf !== this.openPart()) this.front.set('chat');
  }

  /** The group of a comment: the reading it comes from, or the author's own. */
  group(comment: Comment): CommentGroup | null {
    return groupOf(comment, this.groups());
  }

  /** The open comments of the part, by group, in the order the groups go. */
  readonly openByGroup = computed(() => openByGroup((this.cards() ?? []).map(({ comment }) => comment), this.openWork.work()?.readings ?? []));

  /** Whether a group is among those shown: all are, until the author picks some. */
  includes(id: string): boolean {
    return this.filter().length === 0 || this.filter().includes(id);
  }

  /** Adds or takes away one group of the filter; every one, or none, is the same as no filter. */
  toggleGroup(id: string): void {
    const all = this.groups().map((group) => group.id);
    const shown = this.filter().length === 0 ? all : this.filter();
    this.show(shown.includes(id) ? shown.filter((item) => item !== id) : [...shown, id]);
  }

  /** Narrows the list to these groups; none, or every one, shows them all. */
  show(ids: readonly string[]): void {
    this.filter.set(ids.length === this.groups().length ? [] : ids);
  }
  readonly visible = computed(() => this.filtered().filter(({ comment, ranges }) =>
    this.resolved() ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0));
  /** Whether any comment is no longer open: only then is there a second list to switch to. */
  readonly hasResolved = computed(() => this.filtered().some(({ comment }) => comment.status !== 'open'));
  readonly detached = computed(() => this.filtered().filter(({ comment, ranges }) =>
    !this.resolved() && comment.author !== 'vivarium' && comment.status === 'open' && ranges.length === 0));
  /** No comment of any kind yet, apart from any filter: the panel then only says what puts one there. */
  readonly nothing = computed(
    () => !this.visible().length && !this.detached().length && !this.resolved() && !this.hasResolved() && !this.present().length,
  );

  constructor() {
    effect(() => {
      const loaded = this.session.loaded();
      const workId = this.openWork.id() ?? null;
      untracked(() => this.onLoaded(workId, loaded));
    });
    this.session.standBeside({
      shown: (view, same) => this.shown(view, same),
      written: (text) => { if (text) this.place(); },
      edited: () => this.place(),
      rootMoved: () => this.rootMoved(),
    });
    this.engine.onCommentCreated(({ workId, branchId }) => this.stale(workId, branchId)).catch(() => undefined);
    this.followUpdates();
  }

  /** A text went in the editor, or none stays. */
  private shown(view: BranchView | null, same: boolean): void {
    if (!same) this.chosen.set(null);
    this.draw(view?.comments ?? null);
  }

  private draw(cards: CommentCard[] | null): void {
    this.drawn.set(cards);
    this.bridge.editor?.comments.show(cards ?? [], this.chosen());
  }

  /** The words of the text moved: each card says where its own are now. */
  private place(): void {
    const cards = this.cards();
    if (!cards?.length) return;
    const placements = this.bridge.editor?.comments.placements() ?? [];
    const ranges = new Map(placements.map((placement) => [placement.id, placement.ranges]));
    this.drawn.set(cards.map((card) => ({ ...card, ranges: ranges.get(card.comment.id) ?? card.ranges })));
  }

  private rootMoved(): void {
    const work = this.openWork.id();
    const loaded = this.session.loaded();
    if (work && loaded) this.stale(work, loaded.view.id);
  }

  private stale(workId: string, branchId: string): void {
    const key = JSON.stringify([workId, branchId]);
    this.updates.update((updates) => new Map(updates).set(key, (updates.get(key) ?? 0) + 1));
  }

  /** Refresh saved ranges only when they describe the document currently in the editor. */
  private followUpdates(): void {
    let refreshed: { loaded: Loaded; update: number; revision: string } | null = null;
    effect((onCleanup) => {
      const editor = this.savedEditor();
      if (!editor) return;
      const { work, loaded, stamp } = editor;
      const update = this.updates().get(JSON.stringify([work.id, loaded.view.id])) ?? 0;
      const revision = loaded.revision;
      if (!update && !this.formerNamesNeedRefresh(loaded)) return;
      if (refreshed?.loaded === loaded && refreshed.update === update && refreshed.revision === revision) return;
      let current = true;
      onCleanup(() => { current = false; });
      void this.engine.branchComments(work.id, loaded.view.id, revision).then((cards) => {
        if (!current || loaded !== this.session.loaded() || loaded.revision !== revision || stamp !== this.session.editSerial() || this.session.editorBusy()) return;
        this.draw(cards);
        refreshed = { loaded, update, revision };
      }).catch(() => undefined);
    });
  }

  private savedEditor(): { work: WorkView; loaded: Loaded; stamp: number } | null {
    const work = this.openWork.work();
    const loaded = this.session.loaded();
    const stamp = this.session.editSerial();
    return work && loaded && !this.session.editorBusy() && stamp === this.session.savedSerial() ? { work, loaded, stamp } : null;
  }

  private formerNamesNeedRefresh(loaded: Loaded): boolean {
    const { catalogue } = this.rootList;
    return loaded.revision !== loaded.view.revision && catalogue.hasValue()
      && catalogue.value().roots.some((root) => root.formerNames.length > 0);
  }

  private onLoaded(workId: string | null, loaded: Loaded | null): void {
    const branch = loaded?.view.id ?? null;
    const part = this.part();
    const samePart = branch === part.branch && workId === part.work;
    if (!samePart) this.part.set({ work: workId, branch });
    const note = this.note();
    this.anchor.set(note && loaded && this.anchorOf(note, loaded));
    if (samePart) return;
    this.rejecting.set(null);
    this.filter.set([]);
    this.decided.set(false);
    this.loose.set(false);
    this.failure.set(null);
  }

  select(id: string): void {
    this.front.set('comentarios');
    this.decided.set(false);
    this.filter.set([]);
    this.chosen.set(id);
    this.bridge.editor?.comments.activate(id);
  }

  async openFormerMention(row: MentionRow, rootId: string): Promise<void> {
    await this.work.openMentionBranch(row);
    const open = this.session.loaded();
    if (open?.view.id !== row.branchId || open.revision !== row.revision || this.roots.active()) return;
    this.front.set('comentarios');
    const block = open.view.blocks[row.paragraph];
    const card = this.cards()?.find(({ comment, ranges }) => comment.author === 'vivarium' && comment.root === rootId
      && ranges.some((range) => range.blockId === block?.id && range.start === row.start && range.end === row.end));
    if (card) this.select(card.comment.id);
  }

  begin(quote: string, ranges: CommentRange[]): void {
    const loaded = this.session.loaded();
    if (!loaded) return;
    const said = new Map((this.bridge.editor?.edits() ?? []).flatMap((edit) => {
      const block = blockOfEdit(edit, newUuid);
      return block ? [[block.id, blockKey(block)] as const] : [];
    }));
    // Words she already had in the box go with her to the new fragment.
    const text = this.draftText();
    this.note.begin({ id: newUuid(), quote, ranges, blocks: ranges.map(({ blockId }) => said.get(blockId) ?? ''), text: '' });
    this.anchor.set({ loaded, ranges, stamp: this.session.editSerial() });
    if (text) this.write(text);
  }

  /** She types in the box. */
  write(text: string): void {
    const note = this.note();
    if (note) this.note.set({ ...note, text });
  }

  /** Closes the box and leaves the fragment as it was; nothing is kept. */
  dismiss(): void {
    this.note.drop();
    this.anchor.set(null);
  }

  /** The fragment in the text as it was loaded again, whose blocks are numbered anew: each by what it said, when only one says it. */
  private anchorOf(note: Note, loaded: Loaded): Anchor {
    const blocks = loaded.view.blocks.map((block) => ({ id: block.id, said: blockKey(block) }));
    const ranges = note.ranges.flatMap((range, index) => {
      const [found, ...others] = blocks.filter(({ said }) => said === note.blocks[index]);
      return found && !others.length ? [{ ...range, blockId: found.id }] : [];
    });
    return { loaded, stamp: this.session.editSerial(), ranges: ranges.length === note.ranges.length ? ranges : [] };
  }

  async keep(text: string): Promise<string | null> {
    const draft = this.draft();
    if (!draft || !text.trim()) return null;
    if (!draft.ranges.length || draft.stamp !== this.session.editSerial() || draft.loaded !== this.session.loaded()) {
      this.failure.set({ id: draft.id, kind: 'stale' });
      return null;
    }
    const key = this.noteKey();
    const result = await this.perform({ kind: 'note', id: draft.id, ranges: draft.ranges, text });
    if (result !== 'done') return null;
    this.forms.drop(key);
    if (this.noteKey() !== key || this.session.loaded() !== draft.loaded) return null;
    this.anchor.set(null);
    this.select(draft.id);
    return draft.id;
  }

  accept({ comment: { id, quote, proposal }, ranges }: CommentCard): void {
    if (proposal !== null) void this.perform({ kind: 'accept', id, ranges, quote, proposal });
  }

  /** «Marcar como resuelto»: closes the comment without applying or rejecting it. */
  resolve({ comment: { id } }: CommentCard): void {
    void this.perform({ kind: 'resolve', id });
  }

  /** «Borrar comentario»: removes the comment's record, never the prose. */
  async remove({ comment: { id } }: CommentCard): Promise<boolean> {
    return (await this.perform({ kind: 'delete', id })) === 'done';
  }

  reject(reason: CommentReason | null): void {
    const comment = this.confirming();
    this.rejecting.set(null);
    if (comment) void this.perform({ kind: 'reject', id: comment.id, proposal: comment.proposal, reason });
  }

  /** Flushes typing and mirrors a saved review action while holding the editor's revision still. */
  async review(action: CommentAction): Promise<ReviewResult> {
    const loaded = this.session.loaded();
    const work = this.openWork.work();
    const stamp = this.session.editSerial();
    if (!loaded || !work || !this.bridge.editor || this.session.reading()) return 'failed';
    let result: ReviewResult = 'failed';
    await this.session.settled(async () => {
      if (this.session.loaded() !== loaded || this.session.editSerial() !== stamp) {
        result = 'stale';
        return;
      }
      result = await this.writeReview(work.id, loaded, action);
    });
    return result;
  }

  private async writeReview(workId: string, loaded: Loaded, action: CommentAction): Promise<ReviewResult> {
    try {
      const receipt = await this.engine.commentAction(workId, loaded.view.id, loaded.revision, action);
      this.reviewed(loaded, receipt, action);
      return receipt.recorded ? 'done' : 'pending';
    } catch (error) {
      return error instanceof EngineError && ['staleComment', 'externalEditConflict'].includes(error.code)
        ? 'stale' : 'failed';
    }
  }

  private reviewed(loaded: Loaded, receipt: CommentReceipt, action: CommentAction): void {
    const before = loaded.revision;
    loaded.revision = receipt.revision;
    if (receipt.blocks && action.kind === 'accept') {
      if (receipt.reading_minutes !== null) loaded.readingMinutes.set(receipt.reading_minutes);
      this.bridge.editor?.proposals.apply(receipt.blocks, action.ranges, before, receipt.revision);
      this.session.rewritten();
    }
    this.draw(receipt.cards);
  }

  private async perform(action: CommentAction): Promise<string> {
    if (this.busy()) return 'failed';
    this.failure.set(null);
    this.busy.set(action.id);
    try {
      const outcome = await this.review(action);
      if (outcome !== 'done') this.failure.set({ id: action.id, kind: outcome });
      if (outcome === 'stale') this.loose.set(true);
      return outcome;
    } finally {
      this.busy.set(null);
    }
  }
}
