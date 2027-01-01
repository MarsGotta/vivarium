// Plain TypeScript, no framework: what a paragraph that is only a link, or only pictures, is drawn as (P20). Nothing here
// asks the network for anything: a page's card says its words and the host of its address.

export type LinkCard =
  | { readonly kind: 'page'; readonly title: string; readonly host: string }
  /** A file kept beside the document: `path` is the link as the document writes it, decoded. */
  | { readonly kind: 'file'; readonly name: string; readonly path: string };

function decoded(text: string): string {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}

function hostOf(address: string): string {
  try {
    return new URL(address).hostname.replace(/^www\./, '');
  } catch {
    return '';
  }
}

/** The card of a link that stands alone: a page's address, or a file of a folder of files. Other links stay links. */
export function cardOf(words: string, href: string): LinkCard | null {
  if (/^https?:\/\//i.test(href)) {
    const host = hostOf(href);
    return host ? { kind: 'page', title: words, host } : null;
  }
  const path = decoded(href);
  const inside = /^[^/:]+\.assets\/[^/]+$/.test(path) && !/\.md$/i.test(path);
  return inside ? { kind: 'file', name: words || path.slice(path.indexOf('/') + 1), path } : null;
}

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'] as const;

/** What a file weighs, as the Mac says it: «1,2 MB». */
export function weightLine(bytes: number): string {
  const step = bytes < 1000 ? 0 : Math.min(UNITS.length - 1, Math.floor(Math.log10(bytes) / 3));
  return new Intl.NumberFormat('es-ES', { style: 'unit', unit: UNITS[step], maximumFractionDigits: step > 1 ? 1 : 0 }).format(bytes / 1000 ** step);
}

export interface Picture {
  readonly alt: string;
  readonly path: string;
}

const PICTURE = /^!\[((?:\\.|[^\]\\])*)\]\((?:<([^<>]+)>|([^()\s]+))\)$/;

/** The pictures of a paragraph that is pictures one after the other, each on its line; null when it holds anything else. */
export function picturesIn(text: string): Picture[] | null {
  const found = text.split('\n').map((line) => PICTURE.exec(line.trim()));
  if (found.length < 2 || found.some((picture) => picture === null)) return null;
  return found.map((picture) => ({ alt: picture![1]!.replace(/\\(.)/g, '$1'), path: picture![2] ?? picture![3]! }));
}
