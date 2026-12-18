import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RootStore } from '../../state/root.store';

/** One calm line under the head of a root when a picture or a file was not added, and why. */
@Component({
  selector: 'vv-root-media-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@if (roots.mediaNotice(); as line) {
    <p class="vv-meta media-notice" role="status">{{ line }}</p>
  }`,
  styles: `
    :host {
      display: contents;
    }
    .media-notice {
      margin: -10px 0 -6px;
    }
  `,
})
export class RootMediaNotice {
  protected readonly roots = inject(RootStore);
}
