import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiIcon, KiStatus } from '@kimen/angular';
import { AuthorPages } from '../../state/shell/author-pages';
import { CloudStore } from '../../state/cloud/cloud.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { VersionsDesk } from './versions-desk';

/** Beside «Guardado»: how the copy is, and the way to its page. Nothing while there is no copy. */
@Component({
  selector: 'vv-cloud-bar-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiStatus],
  template: `
    @if (cloud.bar(); as bar) {
      <ki-button variant="quaternary" size="xs" (click)="show()">
        <span slot="start" class="mark">@if (bar.warns) {<ki-status tone="warning" aria-hidden="true" />}<ki-icon [name]="bar.icon" aria-hidden="true" /></span>{{ bar.text }}
      </ki-button>
    }
  `,
  styles: `
    :host { display: inline-flex; align-items: center; }
    :host([hidden]) { display: none; }
    ki-button { --ki-button-xs-gap: 5px; }
    .mark { display: inline-flex; align-items: center; gap: 5px; width: auto; height: auto; }
    .mark ki-icon { width: 13px; height: 13px; }
  `,
  // With no copy it takes no place, nor the room between two items of the bar.
  host: { '[hidden]': '!cloud.bar()' },
})
export class CloudBarButton {
  protected readonly cloud = inject(CloudStore);
  private readonly pages = inject(AuthorPages);
  private readonly session = inject(EditorSessionStore);
  private readonly desk = inject(VersionsDesk);

  /** To the two versions where they are, when that is what waits; else to the page of the copy. */
  protected async show(): Promise<void> {
    const waiting = this.cloud.bar()?.warns === false ? this.cloud.status().questions.find((one) => this.desk.placed(one)) : undefined;
    if (waiting) return void await this.desk.open(waiting);
    if (!await this.session.flushPending()) return;
    await this.pages.showCloud();
  }
}
