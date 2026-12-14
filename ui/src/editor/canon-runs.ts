// A root's text may hold a run of links to the scenes of the canon («**Escenas de la temporada 1.** [T1E01 · …](…) · [T1E02 · …](…)…»).
// Its page shows the run as one line that opens Canon, «Escenas de la temporada 1 · 5 en Canon», never as a wall of links. Display
// only: the paragraph stays in the document as the author wrote it, and nothing of the line is saved.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';

export const CANON_RUNS = new PluginKey<DecorationSet>('vivarium-canon-runs');

/** How a run is said and what its line opens. */
export interface CanonRunOptions {
  readonly line: (lead: string, count: number) => string;
  readonly tip: string;
  readonly open: () => void;
}

/** How many links a paragraph needs to be a run of scenes rather than a sentence that links a few words. */
const LEAST = 3;
/** What may stand between two links of a run: the separators the author puts between them. */
const BETWEEN = /^[\s·.,;|•-]*$/;

interface Run {
  readonly lead: string;
  readonly count: number;
}

function hasMark(node: ProseNode, name: string): boolean {
  return node.marks.some((mark) => mark.type.name === name);
}

function hrefOf(node: ProseNode): string | null {
  const mark = node.marks.find((item) => item.type.name === 'link');
  const href: unknown = mark?.attrs['href'];
  return typeof href === 'string' ? href : null;
}

/** What a piece of a paragraph is to a run: words of its bold lead, a link (with its target), a separator, or anything else. */
type Piece = { readonly kind: 'lead'; readonly text: string } | { readonly kind: 'link'; readonly href: string } | { readonly kind: 'between' | 'other' };

function pieceOf(child: ProseNode, leading: boolean): Piece {
  if (!child.isText) return { kind: 'other' };
  const href = hrefOf(child);
  if (href !== null) return { kind: 'link', href };
  if (leading && hasMark(child, 'bold')) return { kind: 'lead', text: child.text ?? '' };
  return { kind: BETWEEN.test(child.text ?? '') ? 'between' : 'other' };
}

/** A paragraph that is a bold lead and then only links and their separators: its lead's words and how many links it holds. */
export function canonRun(node: ProseNode): Run | null {
  if (node.type.name !== 'paragraph') return null;
  let lead = '';
  let count = 0;
  let previous: string | null = null;
  let plain = true;
  node.forEach((child) => {
    const piece = pieceOf(child, count === 0);
    if (piece.kind === 'lead') lead += piece.text;
    if (piece.kind === 'link' && piece.href !== previous) count += 1;
    if (piece.kind === 'other') plain = false;
    previous = piece.kind === 'link' ? piece.href : null;
  });
  const words = lead.trim().replace(/[.:]+$/, '');
  return plain && words && count >= LEAST ? { lead: words, count } : null;
}

function lineOf(run: Run, options: CanonRunOptions): HTMLElement {
  const line = document.createElement('p');
  line.className = 'vv-canon-run';
  line.contentEditable = 'false';
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'vv-canon-run-link';
  button.title = options.tip;
  button.textContent = options.line(run.lead, run.count);
  button.addEventListener('click', (event) => {
    event.preventDefault();
    options.open();
  });
  line.append(button);
  return line;
}

/** Each run of the text hidden, with its one line in its place. */
export function canonRunDecorations(doc: ProseNode, options: CanonRunOptions): DecorationSet {
  const decorations: Decoration[] = [];
  doc.forEach((node, at) => {
    const run = canonRun(node);
    if (!run) return;
    decorations.push(Decoration.node(at, at + node.nodeSize, { class: 'vv-canon-run-source' }));
    decorations.push(Decoration.widget(at, () => lineOf(run, options), {
      side: -1,
      key: `canon-run:${run.lead}:${run.count}`,
      stopEvent: () => true,
      ignoreSelection: true,
    }));
  });
  return DecorationSet.create(doc, decorations);
}

export const CanonRuns = Extension.create<{ run: CanonRunOptions | null }>({
  name: 'canonRuns',
  addOptions: () => ({ run: null }),
  addProseMirrorPlugins() {
    const options = this.options.run;
    if (!options) return [];
    return [new Plugin({
      key: CANON_RUNS,
      state: {
        init: (_, state) => canonRunDecorations(state.doc, options),
        apply: (tr, old) => (tr.docChanged ? canonRunDecorations(tr.doc, options) : old),
      },
      props: { decorations: (state) => CANON_RUNS.getState(state) },
    })];
  },
});
