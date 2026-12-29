import { Injectable, computed, effect, inject, resource, signal, untracked } from '@angular/core';
import { es, fill } from '../copy/es';
import type { BranchNode, PropertyValueView, PropertyView, TemplateView, UsedProperty } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { emptyValue, sameName, resolvePath } from '../rules/properties';
import { type RootLink, type RootRow, inTemplateOrder, missingOf, movedValue, othersOf, rowsOf, shortNameOf, shownProperty } from '../rules/root-page';
import { dayAndMonth } from '../rules/timeline-days';
import { RootPropertiesStore, stale } from './root-properties.store';
import { RootStore } from './root.store';
import { TemplatesStore } from './templates.store';
import { WorkStore } from './work.store';

export type { RootRow };

export interface Notice {
  readonly text: string;
  readonly undo: (() => void) | null;
}

const NOTICE_MS = 10_000;

/** What the page of the open root shows, from its file and its template, and the changes it asks for. */
export type { RootLink };

@Injectable({ providedIn: 'root' })
export class RootPageStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly templateChanges = inject(TemplatesStore);
  private readonly work = inject(WorkStore);
  private readonly said = inject(RootPropertiesStore);
  readonly selected = this.said.selected;
  readonly data = this.said.data;
  readonly page = this.said.page;
  /** Every connection of this root, whichever of the two files writes it. */
  readonly connections = computed<RootLink[]>(() => {
    const here = this.roots.view()?.summary.id ?? '';
    const own = (this.said.data()?.connections ?? []).map((one) => ({ file: here, with: one.with, other: resolvePath(here, one.with) ?? '', labels: one.labels }));
    const theirs = (this.said.page()?.incoming ?? []).map(({ from, connection }) => ({ file: from, with: connection.with, other: from, labels: connection.labels }));
    return [...own, ...theirs];
  });
  readonly nodes = computed<readonly BranchNode[]>(() => this.work.work()?.nodes ?? []);
  readonly rootId = computed(() => this.roots.view()?.summary.id ?? '');
  readonly catalogue = computed(() => (this.roots.catalogue.hasValue() ? this.roots.catalogue.value().roots : []));
  readonly name = computed(() => this.roots.view()?.summary.name ?? '');
  /** How the page names the root in its own buttons: by its first other name, or by its name. */
  readonly shortName = computed(() => shortNameOf(this.name(), this.roots.view()?.summary.aliases ?? []));
  /** Read only where a property holds a moment: the chronology of the work. */
  private readonly chronology = resource({
    params: () => (this.said.data()?.properties.some((property) => property.holds === 'moment') ? this.work.work()?.id : undefined),
    loader: ({ params }) => this.engine.workTimeline(params, null, null),
  });
  /** The day of each part, «20 nov», as its «Cuándo» says it or the one of the branch that holds it. */
  readonly days = computed(() => {
    const view = this.chronology.hasValue() ? this.chronology.value() : null;
    return new Map((view?.parts ?? []).flatMap((part) => {
      const from = part.episode === null ? undefined : view?.episodes[part.episode]?.from;
      return from ? [[part.id, dayAndMonth(from)] as const] : [];
    }));
  });
  readonly templates = signal<readonly TemplateView[]>([]);
  /** Counts the engine's news that something was written, the templates among it. */
  private readonly written = signal(0);
  private templatesTurn = 0;
  /**
   * The templates are read again when the engine says something was written, when the roots are listed again and when another
   * root is opened or made: a page never keeps an order or a property the templates no longer have.
   */
  private readonly followTemplates = effect(() => {
    const work = this.work.work()?.id;
    const listed = this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : undefined;
    this.written();
    this.opening();
    if (work && listed) untracked(() => void this.readTemplates(work));
  });
  private readonly opening = computed(() => this.roots.draft()?.id ?? this.roots.view()?.summary.id);
  /** The template of the open root, or of the one being made. */
  readonly template = computed(() => {
    const type = this.roots.draft()?.id ?? this.roots.view()?.summary.typeId;
    return this.templates().find((one) => one.id === type) ?? null;
  });
  /** A root whose file names no template the work has (E147). */
  readonly unknown = computed(() => this.said.data()?.unknownTemplate === true);
  private readonly isFresh = computed(() => this.said.fresh() !== null && this.said.fresh() === this.rootId());
  /** The names of the properties the AI proposed something for, by the kit's field it names. */
  private readonly proposedNames = computed(() => {
    const found = this.roots.proposals.hasValue() ? this.roots.proposals.value() : undefined;
    const keys = new Set((found?.chat ?? []).map((item) => item.proposal.field));
    return (this.roots.view()?.fields ?? []).filter((row) => keys.has(row.field.key)).map((row) => row.field.property ?? row.field.label);
  });
  private readonly pendingNames = computed(() => (this.roots.view()?.fields ?? []).filter((row) => this.roots.pendingField(row.field.key) !== undefined)
    .map((row) => row.field.property ?? row.field.label));
  /** The properties something was kept for from the text, by the heading the root keeps it under. */
  private readonly keptNames = computed(() => (this.roots.kept.hasValue() ? this.roots.kept.value() : []).filter((fact) => fact.heading !== '')
    .map((fact) => this.propertyOf(fact.heading)));
  readonly rows = computed<RootRow[]>(() => {
    const written = this.data()?.properties ?? [];
    const template = this.template()?.properties ?? [];
    const awaited = [...this.proposedNames(), ...this.pendingNames(), ...this.keptNames(), ...(this.isFresh() ? template.filter((one) => one.shownAtCreation).map((one) => one.name) : [])];
    // What was proposed or typed for a field the template does not propose is still shown.
    const fields = new Set((this.roots.view()?.fields ?? []).map((row) => row.field.property ?? row.field.label));
    const proposes = (name: string): boolean => template.some((one) => sameName(one.name, name));
    const loose = [...this.proposedNames(), ...this.pendingNames(), ...this.keptNames().filter((name) => fields.has(name))]
      .filter((name) => !proposes(name) && !written.some((property) => sameName(property.name, name)))
      .map((name) => ({ property: { name, holds: 'text', values: [], options: [] }, written: false, template: null }));
    return inTemplateOrder([...rowsOf(written, template, (property) => this.visible(property), awaited), ...loose], template);
  });
  /** What the data sheet the text opens with says of the root: shown, never rewritten. */
  readonly sheet = computed(() => (this.roots.view()?.fields ?? [])
    .filter((row) => row.fromText && row.values.length > 0)
    .map((row) => ({ name: row.field.property ?? row.field.label, words: row.values.join(' · ') }))
    .filter((one) => !this.rows().some((row) => sameName(row.property.name, one.name))));
  /** What the template proposes that the root does not say yet. */
  readonly missing = computed(() => missingOf(this.template()?.properties ?? [], this.rows()));
  private readonly usedRead = signal<readonly UsedProperty[]>([]);
  /** The properties other roots use that this one does not have and its template does not propose. */
  readonly others = computed(() => othersOf(this.usedRead(), this.rows(), this.template()?.properties ?? []));
  readonly selectedRow = computed(() => {
    const name = this.selected();
    return name === null ? null : this.rows().find((row) => sameName(row.property.name, name)) ?? null;
  });
  readonly notice = signal<Notice | null>(null);
  private noticeTimer: number | null = null;

  private visible(property: PropertyView): boolean {
    return shownProperty(property, this.said.opened(), this.isFresh())
      || [...this.proposedNames(), ...this.pendingNames(), ...this.keptNames()].some((name) => sameName(name, property.name));
  }

  /** A field of the kit keeps its words under its label, which is not always what its property is called. */
  private propertyOf(heading: string): string {
    const field = this.roots.view()?.fields.find((row) => sameName(row.field.label, heading));
    return field ? field.field.property ?? field.field.label : heading;
  }

  headingOf(name: string): string {
    return this.roots.view()?.fields.find((row) => sameName(row.field.property ?? row.field.label, name))?.field.label ?? name;
  }

  async loadOthers(): Promise<void> {
    const work = this.work.work()?.id;
    if (work) this.usedRead.set(await this.engine.usedProperties(work).catch(() => []));
  }

  has(name: string): boolean {
    return (this.data()?.properties ?? []).some((one) => sameName(one.name, name));
  }

  /** Puts a property on the page, with its detail open. One the file does not have is written empty. */
  async add(name: string, holds: string): Promise<void> {
    this.said.open(name);
    if (!this.has(name)) await this.roots.change({ kind: 'add', name, holds });
    this.selected.set(name);
  }

  /** The same, for every root of this template from now on: there it is empty and out of sight until written (E136). */
  async addToTemplate(name: string, holds: string): Promise<boolean> {
    const template = this.template();
    if (!template || !(await this.roots.flush())) return false;
    this.notice.set(null);
    return this.templateChanges.addForAll(template, name, holds);
  }

  constructor() {
    this.engine.onVersionsChanged(() => this.written.update((times) => times + 1)).catch(() => undefined);
  }

  /** Only the answer to the last request is kept. One that fails leaves what was read before. */
  private async readTemplates(work: string): Promise<void> {
    const turn = (this.templatesTurn += 1);
    const list = await this.engine.templates(work).catch(() => null);
    if (list && turn === this.templatesTurn) this.templates.set(list);
  }

  select(name: string | null): void {
    this.selected.set(name);
  }

  /** Says a value. A property only the template knows is written first. */
  put(row: RootRow, value: PropertyValueView, now = false): Promise<boolean> {
    const { name, holds } = row.property;
    if (!this.has(name)) {
      this.said.open(name);
      void this.roots.change({ kind: 'add', name, holds }, false);
    }
    return this.roots.change({ kind: 'put', name, value }, now);
  }

  /** Takes one value out, by its place in the file. */
  removeValue(name: string, index: number): Promise<boolean> {
    return this.roots.change({ kind: 'removeValue', name, index });
  }

  /** Moves a value to another branch, in its place in the file; one already said from there gives way. */
  async moveValue(row: RootRow, index: number, since: string | null): Promise<void> {
    const writes = movedValue(row.property, index, since);
    for (const [at, write] of writes.entries()) {
      const done = this.roots.change(write, at === writes.length - 1);
      if (at === writes.length - 1) await done;
    }
  }

  async remove(name: string): Promise<void> {
    const work = this.work.work()?.id;
    if (!work || !(await this.roots.flush())) return;
    const view = this.roots.view();
    if (!view) return;
    const id = view.summary.id;
    try {
      const { removed, movedOn } = await this.said.remove(work, id, view.revision, name);
      this.data.set(removed.properties);
      this.selected.set(null);
      // A file that had moved on is taken whole, its text too.
      if (movedOn) await this.roots.takeFile(work, id);
      else this.roots.revise(id, removed.properties.revision);
      this.tell(fill(es.rootPage.properties.removed, { property: name, name: this.shortName() }), () => void this.takeBack(work, id, removed.undo));
    } catch (error) {
      this.roots.issue.set(stale(error) ? 'conflict' : 'save');
    }
  }

  private async takeBack(work: string, rootId: string, undo: string): Promise<void> {
    try {
      await this.engine.undoRootRemoval(work, undo);
      this.notice.set(null);
      if (this.rootId() === rootId) await this.roots.open(rootId);
    } catch {
      this.roots.issue.set('save');
    }
  }

  /** «En una línea», saved after a pause in the typing. */
  describe(words: string, now = false): void {
    void this.roots.change({ kind: 'describe', words }, now);
  }

  tell(text: string, undo: (() => void) | null = null): void {
    if (this.noticeTimer !== null) window.clearTimeout(this.noticeTimer);
    this.notice.set({ text, undo });
    this.noticeTimer = window.setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

  value(fields: Partial<PropertyValueView> = {}): PropertyValueView {
    return emptyValue(fields);
  }
}
