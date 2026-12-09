import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../copy/es';
import { WorkStore } from '../../state/work.store';
import { ConflictDialog } from './conflict-dialog';
import { EditorPane } from './editor-pane';
import { Navigator } from './navigator';
import { Panel } from './panel';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
})
export class Workspace {
  protected readonly store = inject(WorkStore);
  protected readonly title = computed(() => this.store.work()?.title ?? '');
  protected readonly crumb = computed(() => this.store.current()?.trail.join(es.titleBar.crumbSeparator) ?? '');

  protected close(): void {
    void this.store.closeWork();
  }
}
