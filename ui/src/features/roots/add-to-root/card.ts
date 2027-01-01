import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import type { AdditionRoot, RootType } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { asName, beside } from '../../../rules/roots/add-to-root';
import type { OpenAddition } from '../../../state/roots/add-to-root.store';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Wait } from '../../../shared/wait';
import type { Added } from './added';
import { ChooseStep } from './choose';
import { Focus } from './focus';
import { KeepStep } from './keep';
import { NewStep } from './new-root';

type Step = { readonly name: 'choose' } | { readonly name: 'keep'; readonly root: AdditionRoot } | { readonly name: 'new'; readonly typed: string };

/** The card beside the selection: which root, then how, or a new one. Never a dialog in the centre. */
@Component({
  selector: 'vv-root-card',
  host: { '(keydown)': 'key($event)', '(document:pointerdown)': 'outside($event)' },
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChooseStep, Focus, KeepStep, KiButton, KiIcon, KiIconButton, NewStep, Wait],
  templateUrl: './card.html',
  styleUrl: './card.css',
})
export class RootCard {
  readonly request = input.required<OpenAddition>();
  readonly added = output<Added>();
  readonly closed = output<void>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly copy = copy;

  protected readonly workId = computed(() => this.openWork.id() ?? '');
  protected readonly options = resource({
    params: () => ({ work: this.workId(), source: this.request().source }),
    loader: ({ params }) => this.engine.additionOptions(params.work, params.source),
  });
  protected readonly types = computed<readonly RootType[]>(() => (this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value().types : []));
  private readonly chosen = signal<Step | null>(null);
  /** She asked to keep the words somewhere else, though they are kept already. */
  protected readonly elsewhere = signal(false);
  protected readonly step = computed<Step>(() => {
    const create = this.request().create;
    return this.chosen() ?? (create === null ? { name: 'choose' } : { name: 'new', typed: create });
  });
  protected readonly saved = computed(() => {
    const saved = this.options.hasValue() ? this.options.value().saved : null;
    return this.step().name === 'choose' && !this.elsewhere() ? saved : null;
  });
  protected readonly savedField = computed(() => {
    const field = this.saved()?.field;
    return field ? fill(copy.savedField, { field }) : '.';
  });
  protected readonly place = computed(() => beside(this.request().anchor, { width: window.innerWidth, height: window.innerHeight }));
  protected readonly root = computed(() => {
    const step = this.step();
    return step.name === 'keep' ? step.root : null;
  });
  protected readonly icon = computed(() => this.types().find((type) => type.id === this.root()?.typeId)?.icon ?? 'file-text');
  protected readonly typeName = computed(() => this.types().find((type) => type.id === this.root()?.typeId)?.label ?? '');

  protected readonly typedName = computed(() => {
    const step = this.step();
    return step.name === 'new' ? step.typed : '';
  });

  protected choose(root: AdditionRoot): void {
    this.chosen.set({ name: 'keep', root });
  }

  protected create(typed: string): void {
    this.chosen.set({ name: 'new', typed: typed || asName(this.request().source.words) });
  }

  protected back(): void {
    this.elsewhere.set(true);
    this.chosen.set({ name: 'choose' });
  }

  protected openSaved(): void {
    const saved = this.saved();
    if (!saved) return;
    this.closed.emit();
    void this.work.openMentionRoot(saved.rootId);
  }

  protected key(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    this.closed.emit();
  }

  /** A press elsewhere lets the card go; a list of one of its fields belongs to it. */
  protected outside(event: PointerEvent): void {
    if (!event.composedPath().includes(this.host.nativeElement)) this.closed.emit();
  }
}
