import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { BLANK, quickAndMore } from '../../rules/templates';
import { TemplatesStore } from '../../state/templates.store';
import { WorkStore } from '../../state/work.store';

export type MenuStep = 'add' | 'more' | 'group';

/**
 * The menu of the «+» of Raíces (MenusRaices): the four templates most used in the work, the rest under «Más
 * plantillas», a blank root, a new group and the templates themselves.
 */
@Component({
  selector: 'vv-new-root-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './new-root-menu.html',
  styleUrl: './new-root-menu.css',
  host: { '[attr.aria-label]': 'name()' },
})
export class NewRootMenu {
  private readonly templates = inject(TemplatesStore);
  private readonly work = inject(WorkStore);
  readonly step = input.required<MenuStep>();
  readonly stepped = output<MenuStep>();
  readonly chosen = output<string>();
  readonly grouped = output<string>();
  readonly edit = output<void>();
  protected readonly words = es.templates;
  protected readonly groupWords = es.roots;
  protected readonly blank = BLANK;
  private readonly offered = computed(() => quickAndMore(this.templates.templates()));
  protected readonly quick = computed(() => this.offered().quick);
  protected readonly anyMore = computed(() => this.offered().more.length > 0);
  protected readonly more = computed(() => [
    { label: null, templates: this.offered().more.filter((one) => one.shipped) },
    { label: es.templates.own, templates: this.offered().more.filter((one) => !one.shipped) },
  ].filter((section) => section.templates.length));
  protected readonly types = computed(() => (this.work.roots.catalogue.hasValue() ? this.work.roots.catalogue.value().types.filter((type) => !type.unlisted) : []));
  protected readonly name = computed(() => {
    if (this.step() === 'more') return fill(this.words.morePlainOf, { species: this.templates.species() });
    return this.step() === 'group' ? this.groupWords.newGroup : this.words.newRoot;
  });
}
