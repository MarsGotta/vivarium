// What the menu of the right button asks of the text: what was pressed, the roots a name of it may be and whether files can be
// put in it.
import type { Editor } from '@tiptap/core';
import type { ProseSpelling } from './prose-spelling';
import { type PointedAt, type TextAt, textAt } from './text-at';

/** One of the roots a name in the text may be, with what the menu of the right button does with it. */
export interface RootChoice {
  readonly name: string;
  readonly open: () => void;
  /** Nothing when there is no AI to ask. */
  readonly ask: (() => void) | null;
  readonly dismiss: () => void;
}

/** What the screen that holds the editor says about its menu. */
export interface MenuHooks {
  /** What the menu of the right button offers over a name: the roots it may be. */
  rootsAt?: (mark: HTMLElement) => Promise<readonly RootChoice[]>;
  /** Whether the menu of the right button keeps to what every text has, as it does while only the text is on screen. */
  plain?: () => boolean;
  /** Whether pictures and files can be put in the text now. */
  files?: () => boolean;
}

export class ProseMenu {
  constructor(private readonly editor: Editor, private readonly spelling: ProseSpelling, private readonly hooks: MenuHooks) {}

  /** The text where the right button was pressed, or where the caret is when nothing was: the menu of the text opens on it. */
  textAt(at: PointedAt | null): TextAt {
    const found = textAt(this.editor.view, at);
    if (this.hooks.plain?.()) return { ...found, spelled: null, mention: null };
    return this.spelling.underlined() ? found : { ...found, spelled: null };
  }

  rootsAt(mark: HTMLElement): Promise<readonly RootChoice[]> {
    return this.hooks.rootsAt?.(mark) ?? Promise.resolve([]);
  }

  takesFiles(): boolean {
    return this.hooks.files?.() ?? false;
  }
}
