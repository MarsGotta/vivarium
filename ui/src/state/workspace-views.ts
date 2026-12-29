import { Injectable, signal } from '@angular/core';

/**
 * Which view of the work stands in the centre (the map, the timeline, the canon or the calendar) and what each one is
 * scoped to. The metrics keep their own state in the metrics store. The workspace owns them; the navigator reads them to
 * mark the entry that is open, and its mode follows them.
 */
@Injectable()
export class WorkspaceViews {
  readonly mapOpen = signal(false);
  readonly mapScope = signal('');
  readonly timelineOpen = signal(false);
  readonly timelineScope = signal('');
  readonly canonOpen = signal(false);
  readonly knowledgeOpen = signal(false);
  readonly calendarOpen = signal(false);
  /** «Ajustes del árbol». */
  readonly treeSettingsOpen = signal(false);
  /** «Buscar en toda la obra». */
  readonly searchOpen = signal(false);
  /**
   * Whether a view or one of the author's pages (Guía de práctica, Tu voz) stands in the centre, over the place the author
   * was in. The lateral then marks only that view's entry, or none when the page has no entry (PropLateral: one selected row).
   */
  readonly centreTaken = signal(false);
}
