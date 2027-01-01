import { Injectable, computed, inject, linkedSignal, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { RootFill, RootType, RootView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { newBlockId } from '../../rules/ids';
import { heldForm } from '../library/held-forms';
import { OpenWorkStore } from '../tree/open-work.store';
import { RootCatalogueStore } from './root-catalogue.store';
import { RootPropertiesStore } from './root-properties.store';
import { type NewRootStart, RootStore } from './root.store';

/** What she has typed for the root being created, and what she keeps of the AI's proposal. */
interface Typed {
  readonly name: string;
  readonly fill: RootFill | null;
  readonly values: Readonly<Record<string, string>>;
  readonly prose: string;
}

/** What asking the AI to fill the root being created has come to. Nothing of it is written. */
export type FillState =
  | { readonly step: 'idle' }
  | { readonly step: 'running' }
  | { readonly step: 'proposal'; readonly fill: RootFill }
  | { readonly step: 'failed'; readonly fill?: RootFill };

/** The root being created (RaizNueva): its form, what the AI proposes for it, and making it. */
@Injectable({ providedIn: 'root' })
export class NewRootStore {
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  private readonly listed = inject(RootCatalogueStore);
  private readonly properties = inject(RootPropertiesStore);
  private readonly roots = inject(RootStore);
  private readonly sentBack = signal<{ readonly work: string; readonly start: NewRootStart } | null>(null);
  /** The new root's form she is sent back to, and its work: the way there is followed by whoever can leave what stands on screen. */
  readonly formAsked = this.sentBack.asReadonly();
  /** The new root's form, kept while she is elsewhere: Escape or creating the root lets it go. */
  private readonly typed = heldForm<Typed>(() => {
    const start = this.roots.started();
    return `root/${this.listed.workId() ?? ''}/${start?.kind.id ?? ''}/${start?.group ?? ''}/${start?.word ?? ''}`;
  }, () => {
    const [work, start] = [this.listed.workId(), this.roots.started()];
    return { name: es.unsaved.where.root, show: () => work && start && this.sentBack.set({ work, start }) };
  }, { name: '', fill: null, values: {}, prose: '' });
  private readonly asked = linkedSignal<number, FillState>({ source: this.roots.departures, computation: () => ({ step: 'idle' }) });
  readonly fillState = this.asked.asReadonly();
  private fillRun = 0;
  readonly name = computed(() => this.typed().name);
  /** What the author will keep of the AI's proposal: its values, which they can still change. */
  readonly fillValues = computed(() => this.typed().values);
  readonly fillProse = computed(() => this.typed().prose);

  /** Opens the form of a new root: with what she left in it, or with the word she came from as its name. */
  prepare(kind: RootType, group: string | null, word = ''): void {
    this.roots.showForm({ kind, group, word });
    if (!this.typed.typed()) this.typed.begin({ name: word, fill: null, values: {}, prose: '' });
    const { fill } = this.typed();
    if (fill) this.asked.set({ step: 'proposal', fill });
  }

  changeName(name: string): void {
    this.typed.set({ ...this.typed(), name });
  }

  /** She does not want the new root: its form is let go. */
  cancelDraft(): void {
    this.typed.drop();
    this.roots.leave();
  }

  async create(): Promise<void> {
    const workId = this.listed.workId();
    const kind = this.roots.draft();
    const name = this.name().trim();
    if (!workId || !kind || !name || this.openWork.held()) return;
    const release = this.openWork.hold();
    try {
      const proposed = this.fillState().step === 'proposal';
      const made = await this.engine.createRoot(workId, kind.id, name, this.roots.started()?.group ?? null);
      const view = await this.roots.openInTurn(workId, made.summary.id);
      if (proposed) await this.keepFill(workId, view);
      else this.showNew(view);
    } catch {
      this.roots.tell('create');
    } finally {
      release();
    }
  }

  /** The root is made: its form has done its work, and its page takes its place. */
  private showNew(view: RootView): void {
    this.typed.drop();
    this.listed.put(view.summary);
    this.roots.show(view);
    this.properties.fresh.set(view.summary.id);
  }

  /**
   * The author created the root with the AI's proposal in the form: what is left of it is written now. If it cannot be, the root is
   * there all the same, so her words go to its page as changes not saved yet.
   */
  private async keepFill(workId: string, view: RootView): Promise<void> {
    const fields = Object.entries(this.fillValues()).filter(([, value]) => value.trim()).map(([key, value]) => ({ key, value: value.trim() }));
    const prose = this.fillProse().trim();
    const blocks = prose
      ? prose.split(/\n{2,}/).map((text) => ({ kind: 'paragraph' as const, id: newBlockId(), runs: [{ text: text.trim(), bold: false, italic: false, strike: false, code: false, link: null }] }))
      : null;
    if (!fields.length && !blocks) return this.showNew(view);
    try {
      this.showNew(await this.engine.saveRoot(workId, view.summary.id, view.revision, { blocks, fields, aliases: [], records: [], confirm: true }));
    } catch (error) {
      this.showNew(view);
      this.roots.keepUnsaved(new Map(fields.map(({ key, value }) => [key, value])), blocks, error);
    }
  }

  /** What the AI proposed for a field of the root being created, while its proposal is shown. */
  filled(key: string): string | undefined {
    return this.fillState().step === 'proposal' ? this.fillValues()[key] : undefined;
  }

  changeFill(key: string, value: string): void {
    const now = this.typed();
    this.typed.set({ ...now, values: { ...now.values, [key]: value } });
  }

  changeFillProse(prose: string): void {
    this.typed.set({ ...this.typed(), prose });
  }

  /** Asks the AI what to write in the root being created. It only proposes. */
  async askFill(): Promise<void> {
    const workId = this.listed.workId();
    const kind = this.roots.draft();
    const name = this.name().trim();
    if (!workId || !kind || !name || this.fillState().step === 'running') return;
    const run = ++this.fillRun;
    const visit = this.roots.departures();
    // A reply that arrives once she has left the form, or stopped it, is let go.
    const wanted = (): boolean => run === this.fillRun && visit === this.roots.departures();
    this.asked.set({ step: 'running' });
    try {
      const fill = await this.engine.fillRoot(workId, kind.id, name);
      if (wanted()) this.showFill(fill);
    } catch {
      if (wanted()) this.asked.set({ step: 'failed' });
    }
  }

  private showFill(fill: RootFill): void {
    const step = fill.fields.length || fill.prose ? 'proposal' : 'failed';
    if (step === 'proposal') this.typed.set({ ...this.typed(), fill, values: Object.fromEntries(fill.fields.map((field) => [field.key, field.value])), prose: fill.prose });
    this.asked.set({ step, fill });
  }

  /** Stops the AI, and ignores a reply that was already on its way. */
  stopFill(): void {
    void this.engine.stopFill().catch(() => undefined);
    this.fillRun += 1;
    this.asked.set({ step: 'idle' });
  }
}
