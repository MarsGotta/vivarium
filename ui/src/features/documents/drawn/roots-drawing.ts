import { ChangeDetectionStrategy, Component, computed, inject, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { RootSummary, RootType } from '../../../engine/bindings';
import { VIEW_FORMS, type ViewForm, rootsViewOf, typeNamed, withField } from '../../../rules/documents/fence';
import { type RootLine, rootLines } from '../../../rules/roots/roots-view';
import { Side } from '../../../shared/side';
import { Wait } from '../../../shared/wait';
import { RootsViewStore } from '../../../state/roots/roots-view.store';
import { Fenced } from './fenced';
import { type Column, type Revision, RootsBoard, RootsCalendar, RootsGallery, RootsTable } from './roots-forms';

let serial = 0;

/** A `vista` fence: the roots of one type, in a table, a board, a gallery or a calendar. A change made here changes the root. */
@Component({
  selector: 'vv-roots-drawing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiMenu, KiMenuItem, RootsBoard, RootsCalendar, RootsGallery, RootsTable, Side, Wait],
  templateUrl: './roots-drawing.html',
  styleUrls: ['./drawing.css', './roots-drawing.css'],
})
export class RootsDrawing extends Fenced {
  private readonly store = inject(RootsViewStore);
  protected readonly words = es.insert;
  protected readonly openWords = es.views.openRoot;
  protected readonly forms = VIEW_FORMS;
  protected readonly formId = `vv-view-form-${(serial += 1)}`;
  protected readonly fence = computed(() => rootsViewOf(this.text()));
  protected readonly type = computed<RootType | null>(() => {
    const fence = this.fence();
    return fence ? typeNamed(this.store.catalogue()?.types ?? [], fence.roots) : null;
  });
  private readonly roots = computed<readonly RootSummary[]>(() => {
    const type = this.type();
    return (this.store.catalogue()?.roots ?? []).filter((root) => root.typeId === type?.id && !root.deprecated && !root.malformed);
  });
  protected readonly read = resource({
    params: () => {
      const work = this.store.workId();
      const roots = this.roots();
      return work && this.type() ? { work, ids: roots.map((root) => root.id), seen: roots.map((root) => root.revision).join() } : undefined;
    },
    loader: ({ params }) => this.store.read(params.work, params.ids),
  });
  protected readonly lines = computed<readonly RootLine[]>(() => {
    const type = this.type();
    return type && this.read.hasValue() ? rootLines(type, this.read.value()) : [];
  });
  /** Whether the words are all there is to show: no work, or a type and a form this work has not. */
  protected readonly unresolved = computed(() => !this.fence() || !this.store.workId() || (this.store.catalogue() !== null && !this.type()));
  protected readonly waiting = computed(() => !this.unresolved() && !this.read.hasValue());
  protected readonly failed = computed(() => (this.read.error() !== undefined || this.store.failed() ? es.roots.listFailed : null));
  private readonly chosen = signal<string | null>(null);
  protected readonly selected = computed(() => this.lines().find((line) => line.id === this.chosen()) ?? null);
  protected readonly columns = computed<readonly Column[]>(() => {
    const type = this.type();
    if (!type) return [];
    const groups = (this.store.catalogue()?.groups ?? []).filter((group) => group.typeId === type.id);
    const of = (id: string): RootLine[] => this.lines().filter((line) => (line.view.summary.groupId ?? '') === id);
    const loose = { id: '', label: type.plural, lines: of('') };
    return [...(loose.lines.length > 0 || groups.length === 0 ? [loose] : []), ...groups.map((group) => ({ id: group.id, label: group.name, lines: of(group.id) }))];
  });
  protected override empty(): boolean {
    return false;
  }

  /** A view has no fields of its own to fill in: opening it goes to its first control. */
  protected override pressed(): void {
    return;
  }

  protected choose(id: string | null): void {
    this.chosen.set(id);
  }

  protected go(id: string): void {
    void this.store.open(id);
  }

  protected shape(form: string): void {
    this.host().write(withField(this.text(), 'forma', form as ViewForm), Date.now());
  }

  protected again(): void {
    this.store.again();
    this.read.reload();
  }

  protected chose(event: Event): void {
    this.shape((event as CustomEvent<{ value: string }>).detail.value);
  }

  protected async revise({ line, value }: Revision): Promise<void> {
    if (!line.key) return;
    if (await this.store.change(line.view, { key: line.key, value })) this.read.reload();
  }

  protected moved({ id, to }: { id: string; to: string }): void {
    const line = this.lines().find((candidate) => candidate.id === id);
    if (line && to) void this.store.move(line.view.summary, to);
  }
}
