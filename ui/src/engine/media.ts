// Where the webview loads a file of the author's space from, and nothing else about media.
//
// The files are served by the engine under `vivarium-media://localhost/<path in the space>`: only media
// files inside the open space, never a hidden folder. A link in a document is relative to the document,
// so the address is built from the work, the document and the link. A link that leaves the space, names
// a hidden folder or points outside the computer has no address: the screen shows its placeholder.

const ADDRESS = 'vivarium-media://localhost/';
const SCHEME = /^[a-z][a-z0-9+.-]*:/i;

/** One piece of a link as the file system names it, or null when it cannot be one. */
function decoded(part: string): string | null {
  try {
    const name = decodeURIComponent(part);
    return name.includes('/') || name.includes('\0') ? null : name;
  } catch {
    return null;
  }
}

/** Follows a link from the folder that holds a document; null when it leaves the work, the space or its visible folders. */
function resolve(start: string[], floor: number, path: string): string[] | null {
  const parts = [...start];
  for (const raw of path.split(/[?#]/)[0].split('/')) {
    const part = decoded(raw);
    if (part === null) return null;
    if (part === '..') {
      if (parts.length <= floor) return null;
      parts.pop();
    } else if (part !== '' && part !== '.') {
      parts.push(part);
    }
  }
  return parts.length > 0 && parts.every((part) => !part.startsWith('.')) ? parts : null;
}

/**
 * The address of the file a document links to, or null when it may not be shown.
 *
 * `workId` is the work the document is in (null for a document of the space itself), `owner` the
 * document's path inside it, and `path` the link as the Markdown writes it, for example
 * `nora-vance.assets/portrait.jpg`.
 */
export function mediaUrl(workId: string | null, owner: string, path: string, thumb?: number): string | null {
  if (!path || path.startsWith('/') || path.includes('\\') || SCHEME.test(path)) return null;
  const start = [...(workId ? [workId] : []), ...owner.split('/').slice(0, -1)];
  const parts = resolve(start, workId ? 1 : 0, path);
  return parts && ADDRESS + parts.map(encodeURIComponent).join('/') + (thumb ? `?thumb=${String(thumb)}` : '');
}

let asked = 0;

/** The same address asked for anew: the webview keeps a picture it has shown, and would show one that is no longer there. */
export function askedAnew(address: string | null): string | null {
  asked += 1;
  return address && `${address}?seen=${String(asked)}`;
}

const IMAGES = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'svg'];
const AUDIO = ['m4a', 'mp3', 'wav', 'aac', 'ogg'];
const VIDEO = ['mp4', 'm4v', 'mov', 'webm'];

/** What a file is by its name, as the engine tells it (`media_kind` of the core), to place a block before the engine has seen it. */
export function kindOfName(name: string): 'image' | 'audio' | 'video' | null {
  const extension = name.split(/[\\/]/).pop()?.split('.').pop()?.toLowerCase() ?? '';
  if (IMAGES.includes(extension)) return 'image';
  if (AUDIO.includes(extension)) return 'audio';
  if (VIDEO.includes(extension)) return 'video';
  return null;
}

/** The file name of a link, for the placeholder of a file that is not there. */
export function fileNameOf(path: string): string {
  const name = path.split('/').pop() ?? path;
  try {
    return decodeURIComponent(name);
  } catch {
    return name;
  }
}
