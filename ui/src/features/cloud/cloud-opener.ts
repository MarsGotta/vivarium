import { Injectable, inject } from '@angular/core';
import { type ChangeRow, destinationOf } from '../../rules/cloud/cloud';
import { AuthorPages } from '../../state/shell/author-pages';
import { CommentsStore } from '../../state/review/comments.store';
import { WorkspaceStore } from '../../state/shell/workspace.store';
import { WorkStore } from '../../state/writing/work.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';

/** «Abrir» and «Ver versiones» of a change: the page gives way to the place the file is. */
@Injectable({ providedIn: 'root' })
export class CloudOpener {
  private readonly pages = inject(AuthorPages);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly comments = inject(CommentsStore);
  private readonly workspace = inject(WorkspaceStore);

  async open(row: ChangeRow): Promise<void> {
    const to = destinationOf(row.path);
    if (!to) return;
    if (!('workId' in to)) return void await (to.kind === 'voice' ? this.pages.showVoice() : this.pages.showPractice('practiceGuide'));
    if (!await this.pages.closeAll()) return;
    if (to.kind === 'root') await this.work.openRequested(to.workId, { rootId: to.id });
    else if (to.kind === 'entry') await this.work.openRequested(to.workId, { place: { kind: 'entry', id: to.id } });
    else if (await this.work.reach(to.workId)) await this.work.openBranch(to.id);
  }

  /** The versions of a text, in the panel beside it. */
  async versions(row: ChangeRow): Promise<void> {
    await this.open(row);
    if (!this.session.current() || destinationOf(row.path)?.kind === 'root') return;
    this.comments.showVersions();
    this.workspace.showPanel(true);
  }
}
