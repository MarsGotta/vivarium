import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { ProseEditor } from '../editor/prose-editor';
import type { Block, RootEdits, RootRecordEdit, RootSummary, RootType, RootValue, RootView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type SaveResult, SaveScheduler, WINDOW_TIMERS } from '../rules/autosave';
import { reorderSiblings } from '../rules/roots';

export interface RootRecordTarget {
  readonly rootId: string;
  readonly key: string;
  readonly row: number;
}

function sameRow(left: RootRecordEdit, right: Pick<RootRecordEdit, 'key' | 'row'>): boolean {
  return left.key === right.key && left.row === right.row;
}

function hasValues(record: RootRecordEdit): boolean {
  return record.values.some((value) => value !== null);
}

@Injectable({ providedIn: 'root' })
export class RootStore {
  private readonly engine = inject(Engine);
  private readonly workId = signal<string | null>(null);
  private readonly scheduler = new SaveScheduler(() => this.save(), WINDOW_TIMERS);
  private readonly fields = signal(new Map<string, string>());
  private readonly aliases = signal<string[]>([]);
  private readonly records = signal<RootRecordEdit[]>([]);
  private readonly editingRecord = signal<RootRecordTarget | null>(null);
  private savingRecords: RootRecordEdit[] = [];
  private proseSerial = 0;
  private savedProse = 0;
  editor: ProseEditor | null = null;

  readonly catalogue = resource({
    params: () => this.workId() ?? undefined,
    loader: ({ params }) => this.engine.listRoots(params),
  });
  readonly draft = signal<RootType | null>(null);
  private readonly draftGroup = signal<string | null>(null);
  readonly aliasRequest = signal<string | null>(null);
  readonly renameTarget = signal<RootSummary | null>(null);
  readonly view = signal<RootView | null>(null);
  readonly loaded = signal<Block[] | null>(null);
  readonly active = computed(() => this.draft() !== null || this.view() !== null);
  readonly type = computed(() => {
    const view = this.view();
    return this.draft() ?? (this.catalogue.hasValue() ? this.catalogue.value().types : []).find((kind) => kind.id === view?.summary.typeId) ?? null;
  });
  readonly busy = signal(false);
  readonly recordTarget = this.editingRecord.asReadonly();
  readonly name = signal('');
  readonly preview = resource({
    params: () => {
      const work = this.workId();
      const type = this.draft()?.id;
      const name = this.name().trim();
      return work && type && name ? { work, type, name, group: this.draftGroup() } : undefined;
    },
    loader: ({ params }) => this.engine.previewRoot(params.work, params.type, params.name, params.group),
  });
  readonly kitName = signal('');
  readonly issue = signal<'open' | 'create' | 'conflict' | 'save' | 'move' | null>(null);
  readonly unsaved = signal(false);
  readonly displayedAliases = computed(() => [...new Set([...(this.view()?.summary.aliases ?? []), ...this.aliases()])]);

  setWork(id: string | null, kit = ''): void {
    this.leave();
    this.renameTarget.set(null);
    this.workId.set(id);
    this.kitName.set(kit);
  }

  leave(): void {
    this.scheduler.reset();
    this.fields.set(new Map());
    this.aliases.set([]);
    this.records.set([]);
    this.editingRecord.set(null);
    this.aliasRequest.set(null);
    this.savedProse = this.proseSerial;
    this.unsaved.set(false);
    this.issue.set(null);
    this.draft.set(null);
    this.draftGroup.set(null);
    this.view.set(null);
    this.loaded.set(null);
  }

  async open(id: string): Promise<void> {
    const workId = this.workId();
    if (!workId) return;
    try {
      const view = await this.engine.openRoot(workId, id);
      this.show(view);
    } catch {
      this.issue.set('open');
    }
  }

  async discardAndReload(): Promise<void> {
    const id = this.view()?.summary.id;
    if (!id || this.busy()) return;
    this.busy.set(true);
    const pending = this.scheduler.hold();
    try {
      await pending;
      this.leave();
      await this.open(id);
      this.catalogue.reload();
    } finally {
      this.scheduler.release();
      this.busy.set(false);
    }
  }

  prepare(kind: RootType, group: string | null): void {
    this.leave();
    this.name.set('');
    this.draftGroup.set(group);
    this.draft.set(kind);
  }

  async create(): Promise<void> {
    const workId = this.workId();
    const kind = this.draft();
    const name = this.name().trim();
    if (!workId || !kind || !name || this.busy()) return;
    this.busy.set(true);
    try {
      const view = await this.engine.createRoot(workId, kind.id, name, this.draftGroup());
      this.updateCatalogue(view.summary);
      this.show(view);
    } catch {
      this.issue.set('create');
    } finally {
      this.busy.set(false);
    }
  }

  async rename(root: RootSummary, name: string): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    const saved = await this.engine.renameRoot(workId, root.id, base, name);
    this.updateCatalogue(saved.summary);
    if (before?.summary.id === root.id) this.view.set(saved);
    else this.show(saved);
  }

  async createGroup(type: string, name: string): Promise<void> {
    const workId = this.workId();
    if (!workId) throw new Error('No open work');
    await this.engine.createRootGroup(workId, type, name);
    this.catalogue.reload();
  }

  async reorder(id: string, target: string, before: boolean): Promise<void> {
    const workId = this.workId();
    if (!workId || !this.catalogue.hasValue()) return;
    const order = reorderSiblings(this.catalogue.value().roots, id, target, before);
    if (!order.length) return;
    try {
      const changed = await this.engine.reorderRoots(workId, order.map((root) => [root.id, root.revision]));
      changed.forEach((root) => this.updateCatalogue(root));
      const view = this.view();
      const summary = changed.find((root) => root.id === view?.summary.id);
      if (view && summary) this.view.set({ ...view, summary, revision: summary.revision });
      this.issue.set(null);
    } catch {
      this.issue.set('move');
      this.catalogue.reload();
    }
  }

  async moveToGroup(root: RootSummary, groupId: string): Promise<boolean> {
    const workId = this.workId();
    if (!workId || root.groupId === groupId) return false;
    const before = this.view();
    const base = before?.summary.id === root.id ? before.revision : root.revision;
    try {
      const saved = await this.engine.moveRootToGroup(workId, root, groupId, base);
      this.updateCatalogue(saved.summary, root.id);
      if (before?.summary.id === root.id) this.show(saved);
      else this.issue.set(null);
      return true;
    } catch {
      this.issue.set('move');
      this.catalogue.reload();
      return false;
    }
  }

  private show(view: RootView): void {
    this.leave();
    this.view.set(view);
    this.loaded.set(view.unreadable === null ? view.blocks : null);
  }

  fieldText(value: RootValue): string {
    return this.fields().get(value.field.key) ?? value.values[0] ?? '';
  }

  changeField(key: string, value: string): void {
    this.fields.update((fields) => new Map(fields).set(key, value));
    this.edited();
  }

  openRecord(key: string, row: number): void {
    const rootId = this.view()?.summary.id;
    const target = this.recordTarget();
    if (!rootId || this.busy() || (target?.key === key && target.row === row)) return;
    this.editingRecord.set({ rootId, key, row });
  }

  closeRecord(target: RootRecordTarget, discard = false): void {
    if (!this.isEditing(target)) return;
    if (discard) this.setRecord(target, this.savingRecords.find((record) => sameRow(record, target)));
    this.editingRecord.set(null);
  }

  recordText(target: RootRecordTarget, column: number, saved: string | null | undefined): string {
    const pending = this.records().find((record) => sameRow(record, target));
    return pending?.values[column] ?? saved ?? '';
  }

  changeRecord(target: RootRecordTarget, column: number, value: string): void {
    if (!this.isEditing(target)) return;
    const field = this.view()?.fields.find((field) => field.field.key === target.key);
    if (!field) return;
    const row = field.records[target.row];
    if (row ? row[column]?.editable : field.editable && target.row === field.records.length) {
      this.changeRecordCell(target, field, column, value);
    }
  }

  private changeRecordCell(target: RootRecordTarget, field: RootValue, column: number, value: string): void {
    const saved = field.records[target.row]?.[column]?.value ?? '';
    const pending = this.records().find((record) => sameRow(record, target));
    const saving = this.savingRecords.find((record) => sameRow(record, target));
    const values = pending?.values.slice() ?? Array<string | null>(Math.max(1, field.field.columns.length)).fill(null);
    // Keep an edit back to the original value if the in-flight save is about to replace it.
    const next = value === saved && saving?.values[column] == null ? null : value;
    if (next === values[column]) return;
    values[column] = next;
    this.setRecord(target, { key: target.key, row: target.row, values });
    this.edited();
  }

  private isEditing(target: RootRecordTarget): boolean {
    return !this.busy() && this.recordTarget() === target && this.view()?.summary.id === target.rootId;
  }

  private setRecord(target: RootRecordTarget, edit: RootRecordEdit | undefined): void {
    this.records.update((records) => {
      const others = records.filter((record) => !sameRow(record, target));
      return edit && hasValues(edit) ? [...others, edit] : others;
    });
  }

  addAlias(alias: string): void {
    const value = alias.trim();
    if (!value || this.displayedAliases().includes(value)) return;
    this.aliases.update((aliases) => [...aliases, value]);
    this.edited();
  }

  changeProse(): void {
    this.proseSerial += 1;
    this.edited();
  }

  async flush(): Promise<boolean> {
    await this.scheduler.flush();
    return !this.scheduler.unsaved;
  }

  private edited(): void {
    this.unsaved.set(true);
    this.scheduler.edited();
  }

  private async save(): Promise<SaveResult> {
    const workId = this.workId();
    const view = this.view();
    const editor = this.editor;
    if (!workId || !view || !editor) return 'failed';
    const serial = this.proseSerial;
    const blocks = serial === this.savedProse ? null : editor.edits();
    const fields = this.fields();
    const aliases = this.aliases();
    const records = this.records();
    if (!blocks && fields.size + aliases.length + records.length === 0) {
      this.unsaved.set(false);
      return 'saved';
    }
    this.savingRecords = records;
    try {
      const changes: RootEdits = { blocks, fields: [...fields].map(([key, value]) => ({ key, value })), aliases, records };
      const saved = await this.engine.saveRoot(workId, view.summary.id, view.revision, changes);
      if (blocks) editor.acknowledge(blocks);
      this.savedProse = serial;
      this.acceptRecords(records);
      this.accept(saved, fields, aliases);
      return 'saved';
    } catch (error) {
      return this.refused(error);
    } finally {
      this.savingRecords = [];
    }
  }

  private acceptRecords(sent: RootRecordEdit[]): void {
    this.records.update((current) => current.map((record) => {
      const saved = sent.find((edit) => sameRow(edit, record));
      if (!saved) return record;
      const values = record.values.map((value, column) => value === saved.values[column] ? null : value);
      return { ...record, values };
    }).filter(hasValues));
  }

  private refused(error: unknown): SaveResult {
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.issue.set(conflict ? 'conflict' : 'save');
    return conflict ? 'conflict' : 'failed';
  }

  private accept(view: RootView, fields: ReadonlyMap<string, string>, aliases: readonly string[]): void {
    this.view.set(view);
    this.fields.update((current) => new Map([...current].filter(([key, value]) => fields.get(key) !== value)));
    this.aliases.update((current) => current.filter((alias) => !aliases.includes(alias)));
    this.updateCatalogue(view.summary);
    this.issue.set(null);
    this.unsaved.set(this.proseSerial !== this.savedProse || this.fields().size > 0 || this.aliases().length > 0 || this.records().length > 0);
  }

  private updateCatalogue(root: RootSummary, oldId = root.id): void {
    if (!this.catalogue.hasValue()) return;
    const catalogue = this.catalogue.value();
    const roots = catalogue.roots.map((old) => old.id === oldId ? root : old);
    if (!roots.includes(root)) roots.push(root);
    this.catalogue.set({ ...catalogue, roots });
  }
}
