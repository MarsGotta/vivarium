// The two ends of the message channel to the editor page, as plain functions so they are tested without a WebView.
import type { FromEditor, ToEditor } from '../../editor-web/protocol';

/** The script that hands one message to the page: `injectJavaScript` runs it; the trailing `true` is what iOS wants back. */
export function scriptFor(message: ToEditor): string {
  // The message is JSON inside a JSON string: the page parses it again, so no character of the author's text can end the script.
  return `window.vivariumEditor.receive(${JSON.stringify(JSON.stringify(message))});true;`;
}

const KINDS = new Set<FromEditor['type']>(['ready', 'loaded', 'edit', 'edits', 'focus', 'answer', 'leaf', 'spellEdited', 'spellMenu', 'selected', 'noteTitle', 'noteEdit', 'marks', 'retry', 'error', 'blockMenu', 'version']);

/** What the page posted, or null when it is not one of the page's messages. */
export function parseFromEditor(data: string): FromEditor | null {
  try {
    const value: unknown = JSON.parse(data);
    if (value === null || typeof value !== 'object') return null;
    const type = (value as { type?: unknown }).type;
    return typeof type === 'string' && KINDS.has(type as FromEditor['type']) ? (value as FromEditor) : null;
  } catch {
    return null;
  }
}
