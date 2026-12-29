import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { initials } from '../../../rules/connections';
import { kindIcon } from '../../../rules/root-page';
import { RootStore } from '../../../state/root.store';

/** The small round mark of a root in a list: a person's initials, and the icon of its kind for every other. */
@Component({
  selector: 'vv-root-mark',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `<span class="vv-ini" aria-hidden="true">@if (icon(); as name) {<ki-icon [name]="name" />} @else {{{ letters() }}}</span>`,
  host: { style: 'display: contents' },
})
export class RootMark {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  private readonly roots = inject(RootStore);
  protected readonly letters = computed(() => initials(this.name()));
  protected readonly icon = computed(() => {
    const listed = this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : null;
    const type = listed?.roots.find((root) => root.id === this.rootId())?.typeId;
    return kindIcon(listed?.types.find((one) => one.id === type));
  });
}
