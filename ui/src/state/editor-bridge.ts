import { Injectable } from '@angular/core';
import type { ProseEditor } from '../editor/prose-editor';

/** Where the stores find the editor that is on screen, if any. */
@Injectable({ providedIn: 'root' })
export class EditorBridge {
  settleDraft: (() => Promise<boolean>) | null = null;
  editor: ProseEditor | null = null;
}
