import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton, KiIcon, KiStatus } from '@kimen/angular';
import { AuthorPages } from '../../state/author-pages';
import { CloudStore } from '../../state/cloud.store';
import { WorkStore } from '../../state/work.store';
import { VersionsDesk } from './versions-desk';

/** Beside «Guardado»: how the copy is, and the way to its page. Nothing while there is no copy. */
@Component({
  selector: 'vv-cloud-bar-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiStatus],
  template: `
    @if (cloud.bar(); as bar) {
      <ki-button variant="quaternary" size="xs" (click)="show()">
        <ki-icon slot="start" [name]="bar.icon" aria-hidden="true" />{{ bar.text }}@if (bar.warns) { <ki-status tone="warning" aria-hidden="true" /> }
      </ki-button>
    }
  `,
  styles: ':host { display: inline-flex; align-items: center; } ki-status { margin-inline-start: 6px; }',
})
export class CloudBarButton {
  protected readonly cloud = inject(CloudStore);
  private readonly pages = inject(AuthorPages);
  private readonly work = inject(WorkStore);
  private readonly desk = inject(VersionsDesk);

  /** To the two versions where they are, when that is what waits; else to the page of the copy. */
  protected async show(): Promise<void> {
    const waiting = this.cloud.bar()?.warns === false ? this.cloud.status().questions.find((one) => this.desk.placed(one)) : undefined;
    if (waiting) return void await this.desk.open(waiting);
    if (!await this.work.flushPending()) return;
    await this.pages.showCloud();
  }
}
