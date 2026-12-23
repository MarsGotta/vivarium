import { Injectable } from '@angular/core';
import type { ProseEditor } from '../editor/prose-editor';
import type { Place } from '../rules/screen';

/** Where the stores find the editor that is on screen, if any. */
@Injectable({ providedIn: 'root' })
export class EditorBridge {
  settleDraft: (() => Promise<boolean>) | null = null;
  editor: ProseEditor | null = null;
  /** Where she is, as the workspace knows it; null while there is no workspace. */
  place: (() => Place) | null = null;
}
