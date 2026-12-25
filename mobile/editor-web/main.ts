// The page the WebView shows: it creates the editor and joins it to React Native's message channel.
import { createEditorHost, type EditorHost } from './host';
import { createNoteHost, type NoteHost } from './note-host';
import type { FromEditor, ToEditor } from './protocol';

interface NativeChannel {
  postMessage(message: string): void;
}
declare global {
  interface Window {
    ReactNativeWebView?: NativeChannel;
    /** The screen calls this with one JSON string per message (`injectJavaScript`). */
    vivariumEditor: { receive(json: string): void };
  }
}

const post = (message: FromEditor): void => window.ReactNativeWebView?.postMessage(JSON.stringify(message));
const element = document.getElementById('editor');
if (!element) throw new Error('the page has no #editor');
// The page holds a part's editor or a note's, whichever its first text asks for.
let host: EditorHost | NoteHost | null = null;
const waiting: ToEditor[] = [];
window.vivariumEditor = {
  receive: (json) => {
    const message = JSON.parse(json) as ToEditor;
    if (host) return host.receive(message);
    if (message.type !== 'note' && message.type !== 'load') return void waiting.push(message);
    host = message.type === 'note' ? createNoteHost(element, post) : createEditorHost(element, post);
    for (const earlier of waiting) host.receive(earlier);
    waiting.length = 0;
    host.receive(message);
  },
};
post({ type: 'ready' });
