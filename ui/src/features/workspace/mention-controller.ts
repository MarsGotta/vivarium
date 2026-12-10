import { DestroyRef, Injectable, inject, signal } from '@angular/core';
import { type MentionGroup, groupMentions } from '../../editor/mention-marks';
import type { ProseEditor } from '../../editor/prose-editor';
import type { MentionMark, MentionParagraph, PreviewRoot, RootMentions } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { type Loaded, WorkStore } from '../../state/work.store';

export interface MentionTarget {
  readonly group: MentionGroup;
  readonly element: HTMLElement;
  readonly top: number;
  readonly bottom: number;
  readonly left: number;
  readonly menu: boolean;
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
  private readonly destroy = inject(DestroyRef);
  private editor: ProseEditor | null = null;
  private loaded: Loaded | null = null;
  private readonly checked = new Map<string, MentionParagraph>();
  private matches: MentionMark[] = [];
  private groups = new Map<string, MentionGroup>();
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
    this.destroy.onDestroy(() => {
      this.request++;
      window.clearTimeout(this.refresh);
      window.clearTimeout(this.leaving);
      this.editor = null;
    });
    this.engine.onMentionRulesChanged((work) => {
      if (work === this.work && this.editor && this.loaded) {
        this.rulesRevision.update((value) => value + 1);
        this.checked.clear();
        this.update(this.editor, work, this.loaded);
      }
    }).then((stop) => this.destroy.destroyed ? stop() : this.destroy.onDestroy(stop)).catch(() => undefined);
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
    this.checked.clear();
    this.matches = [];
    this.groups.clear();
  }

  private async calculate(request: number, editor: ProseEditor, work: string, branch: string): Promise<void> {
    const snapshot = editor.mentionParagraphs();
    const unchanged = new Set(snapshot.filter((item) => sameParagraph(this.checked.get(item.blockId), item)).map((item) => item.blockId));
    const changed = snapshot.filter((item) => !unchanged.has(item.blockId));
    try {
      const marks = changed.length ? await this.engine.branchMentions(work, branch, changed) : [];
      if (request !== this.request) return;
      this.close();
      this.checked.clear();
      for (const paragraph of snapshot) this.checked.set(paragraph.blockId, paragraph);
      this.matches = [...this.matches.filter((mark) => unchanged.has(mark.blockId)), ...marks];
      const groups = groupMentions(this.matches);
      this.groups = new Map(groups.map((group) => [group.key, group]));
      editor.showMentions(groups);
    } catch {
      // The next edit or rule update can ask again.
    }
  }

  show(event: Event, menu = false): void {
    const selected = this.at(event);
    const current = this.target();
    if (!selected || !this.canShow(selected.group, menu)) return;
    if (menu) event.preventDefault();
    this.keepOpen();
    if (current && current.element === selected.element && current.menu === menu) return;
    this.showTarget(selected, menu);
  }

  private canShow(group: MentionGroup, menu: boolean): boolean {
    return menu || (!this.target()?.menu && group.marks.length === 1);
  }

  private showTarget(selected: { element: HTMLElement; group: MentionGroup }, menu: boolean): void {
    this.close();
    this.failed.set(false);
    this.candidates.set([]);
    this.report.set(null);
    const box = selected.element.getBoundingClientRect();
    const target = { ...selected, menu, top: box.top, bottom: box.bottom, left: box.left };
    this.target.set(target);
    this.editor?.focusMention(target.element, target.group.key, true);
    void this.readPreview(target);
  }

  private async readPreview(target: MentionTarget): Promise<void> {
    const work = this.work;
    const roots = new Map<string, Promise<PreviewRoot>>();
    const candidates = await Promise.all(target.group.marks.map(async (mark): Promise<Candidate | null> => {
      try {
        const card = roots.get(mark.rootId) ?? this.engine.mentionPreview(work, mark.rootId);
        roots.set(mark.rootId, card);
        return { mark, root: await card };
      } catch {
        return null;
      }
    }));
    if (this.target() !== target) return;
    const available = candidates.filter((candidate) => candidate !== null);
    this.candidates.set(available);
    if (!available.length) this.close();
    if (!target.menu && available[0]) void this.readReport(target, available[0].mark.rootId);
  }

  private async readReport(target: MentionTarget, rootId: string): Promise<void> {
    try {
      const draft = this.loaded && this.editor?.mentionDraft(this.loaded.view.id, this.loaded.revision);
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
        this.show(event, true);
        return;
      }
      mark = selected.group.marks[0];
    }
    if (!mark) return;
    event.preventDefault();
    this.close();
    void this.store.openMentionRoot(mark.rootId);
  }

  async dismiss(mark: MentionMark): Promise<void> {
    const target = this.target();
    const loaded = this.loaded;
    if (!target || !loaded || !await this.store.flushPending()) return;
    if (this.loaded !== loaded || this.target() !== target) return;
    try {
      await this.engine.dismissMention(this.work, loaded.view.id, loaded.revision, mark);
      this.checked.delete(mark.blockId);
      if (this.editor && this.loaded === loaded) this.update(this.editor, this.work, loaded);
    } catch {
      if (this.target() === target) this.failed.set(true);
    }
  }

  onKey(event: KeyboardEvent): void {
    if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) this.show(event, true);
  }

  escape(): void {
    const target = this.target();
    this.close();
    if (target?.menu) target.element.focus();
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
    this.editor?.focusMention(target.element, target.group.key, false);
  }

  private at(event: Event): { element: HTMLElement; group: MentionGroup } | null {
    if (!(event.target instanceof Element)) return null;
    const element = event.target.closest<HTMLElement>('[data-mention]');
    const group = element && this.groups.get(element.dataset['mention'] ?? '');
    return element && group ? { element, group } : null;
  }
}

function sameParagraph(previous: MentionParagraph | undefined, current: MentionParagraph): boolean {
  return previous?.text === current.text && previous.index === current.index;
}
