import { Injectable, signal } from '@angular/core';
import type { ProseEditor } from '../../editor/prose-editor';
import type { OnScreen } from '../../rules/shell/screen';

/** Where the stores find the editor that is on screen, if any. */
@Injectable({ providedIn: 'root' })
export class EditorBridge {
  settleDraft: (() => Promise<boolean>) | null = null;
  editor: ProseEditor | null = null;
  /** Whether words of the open text are selected: what the AI is asked to read is then the passage. */
  readonly selected = signal(false);
  /** Where she is, as the workspace knows it; null while there is no workspace. */
  place: (() => OnScreen) | null = null;
}
