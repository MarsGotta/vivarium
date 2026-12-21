// The page the WebView shows: it creates the editor and joins it to React Native's message channel.
import { createEditorHost } from './host';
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
const host = createEditorHost(element, post);
window.vivariumEditor = { receive: (json) => host.receive(JSON.parse(json) as ToEditor) };
post({ type: 'ready' });
