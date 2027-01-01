import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiInput, KiOption, KiSelect, KiSwitch, KiTextarea } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { TemplatePropertyEdit, TemplatePropertyView, TemplateView } from '../../../engine/bindings';
import type { Kind } from '../../../rules/roots/properties';
import { TemplatesStore } from '../../../state/roots/templates.store';
import { HoldsChips } from './holds-chips';
import { kindMark } from './kind-mark';
import { Segments, type Segment } from '../../../shared/segments';

const TAKES_ROOTS = ['root', 'who-knows', 'text-per-root'];
/** A value of the select that stands for several templates written by hand, which stay until she picks another. */
const SEVERAL = '\n';

function typed(event: Event): string {
  return (event.target as HTMLElement & { value?: string }).value ?? '';
}

/** What a property of a template is, on the right of its editor. */
@Component({
  selector: 'vv-property-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [HoldsChips, KiButton, KiIcon, KiIconButton, KiInput, KiOption, KiSelect, KiSwitch, KiTextarea, Segments],
  templateUrl: './property-detail.html',
  styleUrls: ['./property-detail.css', './aside.css'],
})
export class PropertyDetail {
  protected readonly store = inject(TemplatesStore);
  readonly template = input.required<TemplateView>();
  readonly property = input.required<TemplatePropertyView>();
  protected readonly copy = es.templates;
  protected readonly counts: readonly Segment<'one' | 'many'>[] = [{ value: 'one', label: es.templates.one }, { value: 'many', label: es.templates.many }];
  protected readonly icon = computed(() => kindMark(this.property().holds).icon);
  protected readonly takesRoots = computed(() => TAKES_ROOTS.includes(this.property().holds));
  protected readonly several = computed(() => {
    const names = this.property().accepts.map((id) => this.store.templates().find((one) => one.id === id)?.group ?? id);
    return names.length > 1 ? names.join(', ') : null;
  });
  protected readonly accepted = computed(() => (this.several() ? SEVERAL : this.property().accepts[0] ?? ''));
  protected readonly severalValue = SEVERAL;

  protected rename(event: Event): void {
    const name = typed(event).trim();
    if (name && name !== this.property().name) this.change({ name });
  }

  protected help(event: Event): void {
    const help = typed(event).trim();
    if (help !== this.property().help) this.change({ help });
  }

  protected options(event: Event): void {
    const options = typed(event).split('\n').map((line) => line.trim()).filter(Boolean);
    if (options.join('\n') !== this.property().options.join('\n')) this.change({ options });
  }

  protected accept(event: Event): void {
    const value = typed(event);
    if (value !== SEVERAL && value !== this.accepted()) this.change({ accepts: value ? [value] : [] });
  }

  protected howMany(howMany: 'one' | 'many'): void {
    this.change({ howMany });
  }

  protected seen(): void {
    this.change({ shownAtCreation: !this.property().shownAtCreation });
  }

  protected holds(kind: Kind): void {
    if (kind !== this.property().holds) void this.store.askHolds(this.template(), this.property().name, kind);
  }

  protected remove(): void {
    void this.store.removeProperty(this.template(), this.property());
  }

  private change(edit: TemplatePropertyEdit): void {
    void this.store.edit(this.template(), this.property().name, edit);
  }
}
