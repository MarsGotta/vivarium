import { DestroyRef, Injectable, effect, inject, signal, untracked } from '@angular/core';
import type { MentionGroup } from '../../../editor/mention-marks';
import type { ProseEditor } from '../../../editor/prose-editor';
import type { RootChoice } from '../../../editor/prose-menu';
import type { MentionMark, PreviewRoot, RootMentions } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { listenTo } from '../../../rules/listen-to';
import { MentionLedger } from '../../../rules/writing/mention-ledger';
import { ChatStore } from '../../../state/team/chat.store';
import { TextMenuStore } from '../../../state/language/text-menu.store';
import { MentionsStore } from '../../../state/story/mentions.store';
import { WorkStore } from '../../../state/writing/work.store';
import { EditorSessionStore, type Loaded } from '../../../state/writing/editor-session.store';

export interface MentionTarget {
  readonly group: MentionGroup;
  readonly element: HTMLElement;
  readonly top: number;
  readonly bottom: number;
  readonly left: number;
}

interface Candidate {
  readonly mark: MentionMark;
  readonly root: PreviewRoot;
}

const RECALCULATE_AFTER = 70;
const LEAVE_AFTER = 160;

@Injectable()
export class MentionController {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly chat = inject(ChatStore);
  private readonly menu = inject(TextMenuStore);
  private readonly mentions = inject(MentionsStore);
  private readonly destroy = inject(DestroyRef);
  private editor: ProseEditor | null = null;
  private loaded: Loaded | null = null;
  /** What each block was last checked with: a pause asks the engine only about the blocks that changed. */
  private readonly ledger = new MentionLedger();
  /** Whether the editor has no links of this branch yet, so the first answer draws all of them. */
  private empty = true;
  private work = '';
  private request = 0;
  private refresh: number | undefined;
  private leaving: number | undefined;
  readonly target = signal<MentionTarget | null>(null);
  readonly candidates = signal<Candidate[]>([]);
  readonly report = signal<RootMentions | null>(null);
  readonly failed = signal(false);
  readonly rulesRevision = signal(0);

  constructor() {
    // The menu of the text says what can be done with the name: the preview makes room for it.
    effect(() => {
      if (this.menu.open()) untracked(() => this.close());
    });
    this.destroy.onDestroy(() => {
      this.request++;
      window.clearTimeout(this.refresh);
      window.clearTimeout(this.leaving);
      this.editor = null;
    });
    void listenTo(this.destroy, this.engine.onMentionRulesChanged, (work) => {
      if (work === this.work && this.editor && this.loaded) {
        this.rulesRevision.update((value) => value + 1);
        this.ledger.clear();
        this.empty = true;
        this.update(this.editor, work, this.loaded);
      }
    });
  }

  update(editor: ProseEditor, work: string, loaded: Loaded): void {
    this.close();
    if (this.loaded !== loaded) this.reset();
    this.editor = editor;
    this.work = work;
    this.loaded = loaded;
    window.clearTimeout(this.refresh);
    const request = ++this.request;
    this.refresh = window.setTimeout(() => void this.calculate(request, editor, work, loaded.view.id), RECALCULATE_AFTER);
  }

  private reset(): void {
    this.ledger.clear();
    this.empty = true;
  }

  private async calculate(request: number, editor: ProseEditor, work: string, branch: string): Promise<void> {
    const plan = this.ledger.plan(editor.mentions.blocks());
    try {
      const marks = plan.changed.length ? await this.engine.branchMentions(work, branch, plan.changed) : [];
      if (request !== this.request) return;
      this.close();
      const update = this.ledger.apply(plan, marks, editor.mentions.undrawn(this.ledger.linked()));
      if (this.empty) {
        editor.mentions.show(this.ledger.all());
        this.empty = false;
      } else if (update.blocks.size) {
        editor.mentions.update(update.blocks, update.groups);
      }
    } catch {
      // The next edit or rule update can ask again.
    }
  }

  show(event: Event): void {
    const selected = this.at(event);
    const current = this.target();
    if (!selected || this.menu.open() || selected.group.marks.length !== 1) return;
    this.keepOpen();
    if (current?.element !== selected.element) this.showTarget(selected);
  }

  private showTarget(selected: { element: HTMLElement; group: MentionGroup }): void {
    this.close();
    this.candidates.set([]);
    this.report.set(null);
    const box = selected.element.getBoundingClientRect();
    const target = { ...selected, top: box.top, bottom: box.bottom, left: box.left };
    this.target.set(target);
    this.editor?.mentions.focus(target.element, target.group.key, true);
    void this.readPreview(target);
  }

  /** The roots a name of the text may be, with what the menu of the text does with each. */
  async choices(element: HTMLElement): Promise<readonly RootChoice[]> {
    const group = this.ledger.group(element.dataset['mention'] ?? '');
    const found = group ? await this.readRoots(group) : [];
    return found.map(({ mark, root: { name } }) => ({
      name,
      open: () => void this.store.openMentionRoot(mark.rootId),
      ask: !this.chat.noAi() ? () => this.chat.askAboutRoot(name) : null,
      dismiss: () => void this.dismiss(mark),
    }));
  }

  private async readPreview(target: MentionTarget): Promise<void> {
    const available = await this.readRoots(target.group);
    if (this.target() !== target) return;
    this.candidates.set(available);
    if (!available.length) this.close();
    if (available[0]) void this.readReport(target, available[0].mark.rootId);
  }

  private async readRoots(group: MentionGroup): Promise<Candidate[]> {
    const work = this.work;
    const roots = new Map<string, Promise<PreviewRoot>>();
    const candidates = await Promise.all(group.marks.map(async (mark): Promise<Candidate | null> => {
      try {
        const card = roots.get(mark.rootId) ?? this.engine.mentionPreview(work, mark.rootId);
        roots.set(mark.rootId, card);
        return { mark, root: await card };
      } catch {
        return null;
      }
    }));
    return candidates.filter((candidate) => candidate !== null);
  }

  private async readReport(target: MentionTarget, rootId: string): Promise<void> {
    try {
      // An autosave in flight has written the file and not yet told the editor: counting then would take the saved text for the draft.
      await this.session.savingDone();
      if (this.target() !== target) return;
      const draft = this.loaded && this.editor?.mentions.draft(this.loaded.view.id, this.loaded.revision);
      const report = await this.engine.rootMentions(this.work, rootId, draft ?? null);
      if (this.target() === target) this.report.set(report);
    } catch {
      // The root may have been removed outside the app.
    }
  }

  open(event: Event, mark?: MentionMark): void {
    if (!mark) {
      const selected = this.at(event);
      if (!selected) return;
      if (selected.group.marks.length > 1) {
        // One name of several roots: which of them is chosen in the menu of the text.
        this.close();
        this.menu.asked.set(selected.element);
        return;
      }
      mark = selected.group.marks[0];
    }
    if (!mark) return;
    event.preventDefault();
    this.close();
    void this.store.openMentionRoot(mark.rootId);
  }

  /** «Esta no es…»: the name stops being underlined and counted there. */
  private async dismiss(mark: MentionMark): Promise<void> {
    const loaded = this.loaded;
    this.failed.set(false);
    if (!loaded || !await this.session.flushPending() || this.loaded !== loaded) return;
    try {
      await this.mentions.dismiss(this.work, loaded.view.id, loaded.revision, mark);
      this.ledger.forget(mark.blockId);
      if (this.editor && this.loaded === loaded) this.update(this.editor, this.work, loaded);
    } catch {
      this.failed.set(true);
    }
  }

  leave(): void {
    this.keepOpen();
    this.leaving = window.setTimeout(() => this.close(), LEAVE_AFTER);
  }

  keepOpen(): void {
    window.clearTimeout(this.leaving);
  }

  close(): void {
    this.keepOpen();
    const target = this.target();
    if (!target) return;
    this.target.set(null);
    this.editor?.mentions.focus(target.element, target.group.key, false);
  }

  private at(event: Event): { element: HTMLElement; group: MentionGroup } | null {
    if (!(event.target instanceof Element)) return null;
    const element = event.target.closest<HTMLElement>('[data-mention]');
    const group = element && this.ledger.group(element.dataset['mention'] ?? '');
    return element && group ? { element, group } : null;
  }
}

