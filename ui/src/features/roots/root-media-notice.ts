import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { RootMediaStore } from '../../state/roots/root-media.store';

/** One calm line under the head of a root when a picture or a file was not added, and why. */
@Component({
  selector: 'vv-root-media-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `@if (media.mediaNotice(); as line) {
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
  protected readonly media = inject(RootMediaStore);
}
