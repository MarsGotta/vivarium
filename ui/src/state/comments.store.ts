import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { Comment, CommentAction, CommentCard, CommentLabel, CommentRange, CommentReason, MentionRow } from '../engine/bindings';
import { es } from '../copy/es';
import { blockKey, blockOfEdit } from '../rules/blocks';
import { newUuid } from '../rules/ids';
import { EditorBridge } from './editor-bridge';
import { HeldForms, heldForm } from './held-forms';
import { type Loaded, WorkStore } from './work.store';

const LABELS: readonly CommentLabel[] = ['continuidad', 'norma', 'voz', 'oficio', 'gusto'];

export function commentLabel(comment: Comment): CommentLabel | null {
  return comment.label ?? (comment.author === 'author' ? 'gusto' : null);
}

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

@Injectable({ providedIn: 'root' })
export class CommentsStore {
  private readonly work = inject(WorkStore);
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
  readonly tab = signal<'chat' | 'comentarios' | 'versiones' | 'preparar'>('chat');
  /** The labels the list is narrowed to; none picked shows them all. */
  readonly label = signal<readonly CommentLabel[]>([]);
  /** The labels the «Etiquetas» menu lists, in the order EstadosRevision draws them. */
  readonly allLabels: readonly CommentLabel[] = ['continuidad', 'norma', 'oficio', 'voz', 'gusto'];
  readonly resolved = signal(false);
  readonly showDetached = signal(false);
  readonly confirming = signal<Comment | null>(null);
  readonly busy = signal<string | null>(null);
  readonly failure = signal<{ id: string; kind: 'stale' | 'failed' | 'pending' } | null>(null);
  /** The comment being written, while its box is open. */
  readonly draft = computed<Draft | null>(() => {
    const [note, anchor] = [this.note(), this.anchor()];
    return note && anchor ? { id: note.id, quote: note.quote, ...anchor } : null;
  }, { equal: (a, b) => a?.id === b?.id && a?.loaded === b?.loaded && a?.ranges === b?.ranges });
  /** What she has written in the box so far. */
  readonly draftText = computed(() => this.note()?.text ?? '');
  readonly cards = this.work.commentCards;
  readonly active = this.work.activeComment;
  readonly openCount = computed(() => this.filtered().filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length);
  readonly labels = computed(() => LABELS.filter((label) => this.cards()?.some(({ comment }) => commentLabel(comment) === label)));
  private readonly filtered = computed(() =>
    (this.cards() ?? []).filter(({ comment }) => this.label().length === 0 || this.label().includes(commentLabel(comment) as CommentLabel)));
  /** How many comments each label has in the list now: the open ones, or the decided ones, as the list shows. */
  readonly counts = computed(() => {
    const counts = new Map<CommentLabel, number>(LABELS.map((label) => [label, 0]));
    for (const { comment, ranges } of this.cards() ?? []) {
      const label = commentLabel(comment);
      const shown = this.resolved() ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0;
      if (label && shown) counts.set(label, (counts.get(label) ?? 0) + 1);
    }
    return counts;
  });
  /** Whether a label is among those shown: all are, until the author picks some. */
  includes(label: CommentLabel): boolean {
    return this.label().length === 0 || this.label().includes(label);
  }

  /** Adds or takes away one label of the filter; every label, or none, is the same as no filter. */
  toggleLabel(label: CommentLabel): void {
    const shown = this.label().length === 0 ? LABELS : this.label();
    const next = shown.includes(label) ? shown.filter((item) => item !== label) : [...shown, label];
    this.label.set(next.length === LABELS.length ? [] : next);
  }
  readonly visible = computed(() => this.filtered().filter(({ comment, ranges }) =>
    this.resolved() ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0));
  /** Whether any comment is no longer open: only then is there a second list to switch to. */
  readonly hasResolved = computed(() => this.filtered().some(({ comment }) => comment.status !== 'open'));
  readonly detached = computed(() => this.filtered().filter(({ comment, ranges }) =>
    !this.resolved() && comment.author !== 'vivarium' && comment.status === 'open' && ranges.length === 0));
  /** No comment of any kind yet, apart from any filter: the panel then only says what puts one there. */
  readonly nothing = computed(
    () => !this.visible().length && !this.detached().length && !this.resolved() && !this.hasResolved() && !this.labels().length,
  );

  constructor() {
    effect(() => {
      const loaded = this.work.loaded();
      const workId = this.work.work()?.id ?? null;
      untracked(() => this.onLoaded(workId, loaded));
    });
  }

  private onLoaded(workId: string | null, loaded: Loaded | null): void {
    const branch = loaded?.view.id ?? null;
    const part = this.part();
    const samePart = branch === part.branch && workId === part.work;
    if (!samePart) this.part.set({ work: workId, branch });
    const note = this.note();
    this.anchor.set(note && loaded && this.anchorOf(note, loaded));
    if (samePart) return;
    this.confirming.set(null);
    this.label.set([]);
    this.resolved.set(false);
    this.showDetached.set(false);
    this.failure.set(null);
  }

  select(id: string): void {
    this.tab.set('comentarios');
    this.resolved.set(false);
    this.label.set([]);
    this.work.selectComment(id);
  }

  async openFormerMention(row: MentionRow, rootId: string): Promise<void> {
    await this.work.openMentionBranch(row);
    const open = this.work.loaded();
    if (open?.view.id !== row.branchId || open.revision !== row.revision || this.work.roots.active()) return;
    this.tab.set('comentarios');
    const block = open.view.blocks[row.paragraph];
    const card = this.cards()?.find(({ comment, ranges }) => comment.author === 'vivarium' && comment.root === rootId
      && ranges.some((range) => range.blockId === block?.id && range.start === row.start && range.end === row.end));
    if (card) this.select(card.comment.id);
  }

  begin(quote: string, ranges: CommentRange[]): void {
    const loaded = this.work.loaded();
    if (!loaded) return;
    const said = new Map((this.bridge.editor?.edits() ?? []).flatMap((edit) => {
      const block = blockOfEdit(edit, newUuid);
      return block ? [[block.id, blockKey(block)] as const] : [];
    }));
    // Words she already had in the box go with her to the new fragment.
    const text = this.draftText();
    this.note.begin({ id: newUuid(), quote, ranges, blocks: ranges.map(({ blockId }) => said.get(blockId) ?? ''), text: '' });
    this.anchor.set({ loaded, ranges, stamp: this.work.editSerial() });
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
    return { loaded, stamp: this.work.editSerial(), ranges: ranges.length === note.ranges.length ? ranges : [] };
  }

  async keep(text: string): Promise<string | null> {
    const draft = this.draft();
    if (!draft || !text.trim()) return null;
    if (!draft.ranges.length || draft.stamp !== this.work.editSerial() || draft.loaded !== this.work.loaded()) {
      this.failure.set({ id: draft.id, kind: 'stale' });
      return null;
    }
    const key = this.noteKey();
    const result = await this.perform({ kind: 'note', id: draft.id, ranges: draft.ranges, text });
    if (result !== 'done') return null;
    this.forms.drop(key);
    if (this.noteKey() !== key || this.work.loaded() !== draft.loaded) return null;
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
    this.confirming.set(null);
    if (comment) void this.perform({ kind: 'reject', id: comment.id, proposal: comment.proposal, reason });
  }

  private async perform(action: CommentAction): Promise<string> {
    if (this.busy()) return 'failed';
    this.failure.set(null);
    this.busy.set(action.id);
    try {
      const outcome = await this.work.review(action);
      if (outcome !== 'done') this.failure.set({ id: action.id, kind: outcome });
      if (outcome === 'stale') this.showDetached.set(true);
      return outcome;
    } finally {
      this.busy.set(null);
    }
  }
}
