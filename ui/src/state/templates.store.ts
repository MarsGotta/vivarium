import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../copy/es';
import type { HoldsPreview, RootType, TemplatePlace, TemplatePropertyEdit, TemplatePropertyView, TemplateSwitch, TemplateView } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { lastAnswer } from '../rules/latest';
import { BLANK, blankKind, freeName } from '../rules/templates';
import { RootStore } from './root.store';
import { SpaceStore } from './space.store';
import { TemplateActions } from './template-actions';
import { WorkStore } from './work.store';

/** The window that asks before a change to the templates (EstadosPlantillas). */
export type TemplateDialog =
  | { readonly kind: 'new'; readonly from: string | null; readonly inEditor: boolean }
  | { readonly kind: 'rename'; readonly template: TemplateView }
  | { readonly kind: 'delete'; readonly template: TemplateView }
  | { readonly kind: 'reset'; readonly template: TemplateView }
  | { readonly kind: 'copy'; readonly template: TemplateView }
  | { readonly kind: 'holds'; readonly template: TemplateView; readonly property: string; readonly holds: string; readonly preview: HoldsPreview }
  | { readonly kind: 'switch'; readonly rootId: string };

export interface TemplateNotice {
  readonly text: string;
  readonly undo: boolean;
}

const NOTICE_MS = 10_000;

/** What was read of one work: its templates and what its species is called. */
interface Read {
  readonly work: string;
  readonly templates: readonly TemplateView[];
  readonly species: string;
}

/** The templates of the open work (P26): what the screen of «Plantillas» shows and every change it makes. */
@Injectable({ providedIn: 'root' })
export class TemplatesStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  private readonly space = inject(SpaceStore);
  private readonly actions = inject(TemplateActions);
  private readonly workId = computed(() => this.work.work()?.id ?? null);
  /** The other trees a template can be copied to; «Copiar a otro árbol…» is only there with one. */
  readonly otherTrees = computed(() => {
    const status = this.space.status();
    const here = this.workId();
    const works = status?.kind === 'space' ? status.works : [];
    return works.filter((one) => one.id !== here && !one.archived && !one.missing);
  });
  private readonly kept = signal<Read | null>(null);
  /** Counts the engine's news that something was written, the templates among it. */
  private readonly written = signal(0);
  private readonly lastRead = lastAnswer();
  /** The templates are read again when the engine says something was written and when the roots are listed again. */
  private readonly follow = effect(() => {
    const work = this.workId();
    const listed = this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : undefined;
    this.written();
    if (work && listed) untracked(() => void this.reread(work));
  });
  private readonly current = computed(() => (this.kept()?.work === this.workId() ? this.kept() : null));
  readonly loaded = computed(() => this.current() !== null);
  readonly templates = computed<readonly TemplateView[]>(() => this.current()?.templates ?? []);
  readonly species = computed(() => this.current()?.species ?? '');
  readonly own = computed(() => this.templates().filter((one) => !one.shipped));
  readonly shipped = computed(() => this.templates().filter((one) => one.shipped));
  /** The id of the row whose detail the list shows on the right: none chosen yet is the first. */
  private readonly chosen = signal<string | null>(null);
  readonly listed = computed(() => this.chosen() ?? this.templates()[0]?.id ?? BLANK);
  readonly editing = computed(() => this.roots.templates()?.editing ?? null);
  readonly edited = computed(() => this.templates().find((one) => one.id === this.editing()) ?? null);
  /** The property whose detail the editor shows on the right. */
  readonly property = signal<string | null>(null);
  readonly detail = computed(() => this.edited()?.properties.find((one) => one.name === this.property()) ?? null);
  readonly dialog = signal<TemplateDialog | null>(null);
  readonly notice = signal<TemplateNotice | null>(null);
  readonly busy = signal(false);
  private timer: ReturnType<typeof setTimeout> | null = null;
  /** The newest question asked about the templates. */
  private reading: Promise<void> = Promise.resolve();
  /** The change being written, for the next one to come after it. */
  private writing: Promise<unknown> = Promise.resolve();
  /** The changes that wait or are being written. */
  private readonly pending = new Set<string | symbol>();

  constructor() {
    this.engine.onVersionsChanged(() => this.written.update((times) => times + 1)).catch(() => undefined);
    this.actions.edit.set((id) => void this.open(id));
    this.actions.change.set((rootId) => this.dialog.set({ kind: 'switch', rootId }));
    // What was said or asked about one work, or one screen, does not follow her to another.
    effect(() => {
      this.workId();
      untracked(() => {
        this.chosen.set(null);
        this.dialog.set(null);
        this.dismiss();
      });
    });
    effect(() => {
      this.editing();
      untracked(() => this.property.set(null));
    });
  }

  /** Asked again whenever there may be news, even while an earlier answer is still on its way. Done when the newest one is here. */
  private async reread(work: string): Promise<void> {
    this.reading = this.read(work);
    let waited: Promise<void> | null = null;
    while (waited !== this.reading) {
      waited = this.reading;
      await waited;
    }
  }

  private async read(work: string): Promise<void> {
    const read = await this.lastRead(async () => ({
      work,
      templates: await this.engine.templates(work),
      species: (await this.engine.species(work)).title,
    }));
    if (read) this.kept.set(read);
  }

  choose(id: string): void {
    this.chosen.set(id);
  }

  /** The list, or the editor of one template, in the place of what stood in the centre. */
  async open(id: string | null): Promise<void> {
    if (id !== null) this.chosen.set(id);
    await this.work.enterRoots(async () => this.roots.openTemplates(id));
  }

  /** The kind of root a template makes, as the list of roots knows it. */
  kind(id: string): RootType | null {
    if (id === BLANK) return blankKind(es.templates.blank, es.templates.without);
    const listed = this.roots.catalogue.hasValue() ? this.roots.catalogue.value().types : [];
    return listed.find((one) => one.id === id) ?? null;
  }

  async newRoot(id: string): Promise<void> {
    const kind = this.kind(id);
    if (!kind) return;
    await this.work.enterRoots(async () => this.roots.prepare(kind, null));
  }

  tell(text: string, undo = false): void {
    this.dismiss();
    // «Deshacer» takes back the last change: with another one on its way, it would not be the one this says.
    this.notice.set({ text, undo: undo && this.pending.size === 0 });
    this.timer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

  dismiss(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    this.notice.set(null);
  }

  /**
   * What she changes while another change is still being written waits for it, and is not lost. With a name, it is made once however
   * many times it is pressed: one more while it waits or is written is the same one, and says false.
   */
  private change(name: string | null, run: (work: string) => Promise<unknown>): Promise<boolean> {
    const work = this.workId();
    const key = name ?? Symbol('a change');
    if (!work || this.pending.has(key)) return Promise.resolve(false);
    this.pending.add(key);
    const mine = this.writing.then(() => this.write(work, run)).finally(() => this.pending.delete(key));
    this.writing = mine.catch(() => undefined);
    return mine;
  }

  /** Runs a change on the work, then reads the roots and their templates again. False when it was refused. */
  private async write(work: string, run: (work: string) => Promise<unknown>): Promise<boolean> {
    // What was said of the change before goes: its «Deshacer» would take this one back.
    this.dismiss();
    this.busy.set(true);
    try {
      await run(work);
      return true;
    } catch {
      this.tell(es.templates.failed);
      return false;
    } finally {
      this.roots.catalogue.reload();
      // What is said next, and what opens, are of the templates as they are now.
      await this.reread(work);
      this.busy.set(false);
    }
  }

  /** «Deshacer» and ⌘Z: the last change to the templates is taken back, and the open root read again. */
  async undo(): Promise<void> {
    this.dismiss();
    const root = this.roots.view()?.summary.id;
    if (root && !(await this.roots.flush())) return;
    if (await this.change(null, (work) => this.engine.undoTemplateChange(work)) && root) await this.roots.open(root);
  }

  async create(title: string, group: string, from: string | null, inEditor: boolean): Promise<void> {
    let made = '';
    const done = await this.change('create', async (work) => (made = await this.engine.createTemplate(work, title, group, from)));
    if (!done) return;
    this.dialog.set(null);
    this.chosen.set(made);
    await this.open(inEditor ? made : null);
    this.tell(es.templates.createdToast, true);
  }

  async rename(id: string, title: string, group: string): Promise<void> {
    if (await this.change('rename', (work) => this.engine.renameTemplate(work, id, title, group))) this.dialog.set(null);
  }

  /** One no root uses goes without a question, and can be taken back. */
  askRemoval(template: TemplateView): void {
    if (template.uses) this.dialog.set({ kind: 'delete', template });
    else void this.remove(template);
  }

  async remove(template: TemplateView): Promise<void> {
    if (!(await this.change('delete', (work) => this.engine.deleteTemplate(work, template.id)))) return;
    this.dialog.set(null);
    this.chosen.set(null);
    await this.open(null);
    this.tell(es.templates.deletedToast, true);
  }

  async reset(template: TemplateView): Promise<void> {
    const species = this.species();
    if (!(await this.change('reset', (work) => this.engine.resetTemplate(work, template.id)))) return;
    this.dialog.set(null);
    this.property.set(null);
    const title = this.templates().find((one) => one.id === template.id)?.title ?? template.title;
    this.tell(fill(es.templates.resetToast, { name: title, species }), true);
  }

  /** Copies to another work; false when that one has a template of that name. */
  async copyTo(id: string, to: string): Promise<boolean> {
    const work = this.workId();
    if (!work) return false;
    try {
      await this.engine.copyTemplate(work, id, to);
      this.dialog.set(null);
      return true;
    } catch {
      return false;
    }
  }

  async addProperty(template: TemplateView): Promise<void> {
    const name = freeName(template.properties, es.templates.newProperty);
    if (await this.change('add', (work) => this.engine.addTemplateProperty(work, template.id, { name, holds: 'text', shownAtCreation: false }))) this.property.set(name);
  }

  /** A new name reaches the roots of the template that have the property, and she is told how many. */
  async edit(template: TemplateView, name: string, edit: TemplatePropertyEdit): Promise<void> {
    const renamed = edit.name?.trim();
    let roots = 0;
    if (!(await this.roots.flush())) return;
    const done = await this.change(null, async (work) => {
      roots = await this.engine.changeTemplateProperty(work, template.id, name, edit);
    });
    if (!done || !renamed || renamed === name) return;
    if (this.property() === name) this.property.set(renamed);
    this.tell(fill(renamedWords(roots), { old: name, name: renamed, count: String(roots) }), true);
  }

  /**
   * «Añadir una propiedad para todas»: it goes into the template, unseen in the roots there are, and can be taken back.
   * The page of a root calls this; false when it was refused.
   */
  async addForAll(template: { readonly id: string; readonly title: string }, name: string, holds: string): Promise<boolean> {
    const done = await this.change('add for all', (work) => this.engine.addTemplateProperty(work, template.id, { name, holds, shownAtCreation: false }));
    if (done) this.tell(fill(es.templates.addedForAll, { name, template: template.title }), true);
    return done;
  }

  async arrange(template: TemplateView, order: TemplatePlace[]): Promise<void> {
    await this.change(null, (work) => this.engine.arrangeTemplate(work, template.id, order));
  }

  async removeProperty(template: TemplateView, property: TemplatePropertyView): Promise<void> {
    let kept = 0;
    const done = await this.change(`take out ${property.name}`, async (work) => {
      kept = (await this.engine.previewTemplateHolds(work, template.id, property.name, property.holds)).roots;
      await this.engine.removeTemplateProperty(work, template.id, property.name);
    });
    if (!done) return;
    this.property.set(null);
    this.tell(fill(es.templates.removed, { property: property.name, kept: keptWords(kept) }), true);
  }

  /** Asks only when a root has something written; nothing changes until she accepts (E145). */
  async askHolds(template: TemplateView, property: string, holds: string): Promise<void> {
    let preview: HoldsPreview | null = null;
    const work = this.workId();
    if (!work) return;
    try {
      preview = await this.engine.previewTemplateHolds(work, template.id, property, holds);
    } catch {
      this.tell(es.templates.failed);
      return;
    }
    if (preview.roots) this.dialog.set({ kind: 'holds', template, property, holds, preview });
    else await this.setHolds(template.id, property, holds);
  }

  async setHolds(id: string, property: string, holds: string): Promise<void> {
    if (await this.change(null, (work) => this.engine.changeTemplateHolds(work, id, property, holds))) this.dialog.set(null);
  }

  async previewSwitch(rootId: string, id: string): Promise<TemplateSwitch | null> {
    const work = this.workId();
    if (!work || !(await this.roots.flush())) return null;
    return this.engine.previewRootTemplate(work, rootId, id).catch(() => null);
  }

  /** Gives a root another template; it keeps everything, and it can be taken back (E143). */
  async switchRoot(rootId: string, id: string): Promise<void> {
    if (!(await this.roots.flush())) return;
    if (!(await this.change('switch', (work) => this.engine.changeRootTemplate(work, rootId, id)))) return;
    this.dialog.set(null);
    await this.roots.open(rootId);
    const template = id === BLANK ? es.templates.blank : this.templates().find((one) => one.id === id)?.title ?? id;
    this.tell(fill(es.templates.switchedToast, { name: this.roots.view()?.summary.name ?? '', template }), true);
  }
}

function renamedWords(roots: number): string {
  if (roots === 0) return es.templates.renamedNone;
  return roots === 1 ? es.templates.renamedOne : es.templates.renamedMany;
}

function keptWords(count: number): string {
  if (count === 0) return es.templates.keptNone;
  return count === 1 ? es.templates.keptOne : fill(es.templates.keptMany, { count: String(count) });
}
