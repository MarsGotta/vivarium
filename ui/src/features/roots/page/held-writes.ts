import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { heldLine } from '../../../rules/roots/root-page';
import { RootPageStore } from '../../../state/roots/root-page.store';
import { RootPropertiesStore } from '../../../state/roots/root-properties.store';

/**
 * What she wrote and the file did not take, because somebody else changed the same thing: her words stay in sight beside
 * what the file says now, which the page shows.
 */
@Component({
  selector: 'vv-held-writes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (line of lines(); track $index) {
      <span class="held">{{ line }}</span>
    }
  `,
  styles: `:host { display: contents; } .held { display: block; white-space: pre-wrap; user-select: text; cursor: text; }`,
})
export class HeldWrites {
  private readonly said = inject(RootPropertiesStore);
  private readonly page = inject(RootPageStore);
  protected readonly lines = computed(() => this.said.held().map((write) => heldLine(write, this.page.shortName(), this.page.catalogue())));
}
