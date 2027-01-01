// Verse: in a poem a single newline inside a paragraph is a line of it, and a blank line is a break
// between stanzas. The editor holds each stanza as one paragraph whose text has a newline for every line
// break, shows it as it stands (the indentation of a line is the author's own), and sends it to the
// engine like any paragraph: the engine writes each newline as one newline, never as two spaces or a
// backslash. These keys and this paste are what make that natural to write.
import { Extension } from '@tiptap/core';
import { type ParseOptions, DOMParser as ProseParser, type Node as ProseNode, type ResolvedPos, type Slice } from '@tiptap/pm/model';
import { Plugin, PluginKey, TextSelection } from '@tiptap/pm/state';
import type { Editor } from '@tiptap/core';
import { PARAGRAPH } from '../rules/writing/blocks';
import { VERSE } from '../rules/writing/rich';

const VERSE_KEY = new PluginKey('vivarium-verse');
const NEWLINE = '\n';

/** What the editor knows of the work it shows: whether the branch is a poem. */
export interface VerseStorage {
  on: boolean;
}

declare module '@tiptap/core' {
  interface Storage {
    verse: VerseStorage;
  }
}

/** What a paste that is not verse answers: nothing, so ProseMirror reads it as it always did. */
const NOT_VERSE = null as unknown as Slice;

/** Whether the cursor is where stanzas live: a paragraph of a poem, or a block of verse in any text. */
function inStanza($pos: ResolvedPos, poem: boolean): boolean {
  const name = $pos.parent.type.name;
  return name === VERSE || (poem && $pos.depth === 1 && name === PARAGRAPH);
}

/** The character right before the cursor, and the one right after, inside its paragraph. */
function around($pos: ResolvedPos): { before: string; after: string } {
  const at = $pos.parentOffset;
  return {
    before: at > 0 ? $pos.parent.textBetween(at - 1, at) : '',
    after: at < $pos.parent.content.size ? $pos.parent.textBetween(at, at + 1) : '',
  };
}

/** Cuts the stanza at the cursor in two, taking away the line break that stood on either side of the cut. */
function splitStanza(editor: Editor): boolean {
  const { $from, $to } = editor.state.selection;
  const [before, after] = [around($from).before, around($to).after];
  return editor
    .chain()
    .command(({ tr }) => {
      const { from, to } = tr.selection;
      tr.delete(before === NEWLINE ? from - 1 : from, after === NEWLINE ? to + 1 : to);
      // A block of verse goes on as verse: splitting at its end would otherwise open a plain line. It keeps what the block says of
      // itself, so that neither half of a stanza kept «Solo para mí» goes out.
      const { parent } = tr.selection.$from;
      tr.split(tr.selection.from, 1, parent.type.name === VERSE ? [{ type: parent.type, attrs: parent.attrs }] : undefined);
      return true;
    })
    .scrollIntoView()
    .run();
}

/** Enter: a new line of the stanza; on an empty line, the stanza ends and the next one begins. */
function enter(editor: Editor, poem: boolean): boolean {
  const { selection } = editor.state;
  if (!inStanza(selection.$from, poem)) return false;
  // Enter on a stanza with nothing in it leaves the verse.
  if (selection.$from.parent.type.name === VERSE && selection.$from.parent.content.size === 0) return editor.commands.setNode(PARAGRAPH);
  if (selection.empty && around(selection.$from).before === NEWLINE) return splitStanza(editor);
  return editor.commands.command(({ tr }) => {
    tr.insertText(NEWLINE);
    return true;
  });
}

/** Joins the paragraph that starts at `at` to the one before it, with a line break between them. */
function joinAsLines(editor: Editor, at: number): boolean {
  return editor.commands.command(({ tr }) => {
    if (!tr.doc.resolve(at).nodeBefore || !tr.doc.resolve(at).nodeAfter) return false;
    const junction = at - 1;
    tr.join(at).insertText(NEWLINE, junction);
    tr.setSelection(TextSelection.create(tr.doc, junction + 1));
    return true;
  });
}

/** Backspace at the start of a stanza takes it up into the one before, as the next line of it. */
function backspace(editor: Editor, poem: boolean): boolean {
  const { selection, doc } = editor.state;
  const { $from } = selection;
  if (!selection.empty || !inStanza($from, poem) || $from.parentOffset !== 0) return false;
  const before = doc.maybeChild($from.index(0) - 1);
  return before?.type === $from.parent.type ? joinAsLines(editor, $from.before(1)) : false;
}

/** Delete at the end of a stanza takes the next one up into it, as the next line. */
function forwardDelete(editor: Editor, poem: boolean): boolean {
  const { selection, doc } = editor.state;
  const { $from } = selection;
  if (!selection.empty || !inStanza($from, poem) || $from.parentOffset !== $from.parent.content.size) return false;
  const after = doc.maybeChild($from.index(0) + 1);
  return after?.type === $from.parent.type ? joinAsLines(editor, $from.after(1)) : false;
}

/** Pasted text: a blank line parts stanzas and a single newline is a line, as it is written. */
function pasted(text: string, context: ResolvedPos): Slice {
  const lines = text.replace(/\r\n?/g, NEWLINE).replace(/^\n+|\n+$/g, '');
  const dom = document.createElement('div');
  for (const stanza of lines.split(/\n[ \t]*\n+/)) {
    const paragraph = document.createElement('p');
    paragraph.textContent = stanza;
    dom.append(paragraph);
  }
  return ProseParser.fromSchema(context.doc.type.schema).parseSlice(dom, { preserveWhitespace: 'full', context });
}

/**
 * Reads what the browser changed in a paragraph as ProseMirror does, except that a newline stays a newline.
 * ProseMirror turns the newlines of a paragraph it did not mark as preformatted into spaces when it reads the
 * browser's own typing, which would join the lines of a stanza at the first letter typed in it.
 */
class VerseParser extends ProseParser {
  constructor(private readonly verse: VerseStorage, base: ProseParser) {
    super(base.schema, base.rules);
  }

  override parse(dom: Node, options?: ParseOptions): ProseNode {
    return super.parse(dom, this.verse.on ? { ...options, preserveWhitespace: 'full' } : options);
  }
}

export const VerseMode = Extension.create<object, VerseStorage>({
  // Below the «/» menu, which takes Enter while it is open.
  name: 'verse',
  priority: 800,
  addStorage() {
    return { on: false };
  },
  addKeyboardShortcuts() {
    const verse = (action: (editor: Editor, poem: boolean) => boolean) => () => action(this.editor, this.storage.on);
    return {
      Enter: verse(enter),
      'Shift-Enter': verse((editor, poem) => inStanza(editor.state.selection.$from, poem) && splitStanza(editor)),
      Backspace: verse(backspace),
      Delete: verse(forwardDelete),
    };
  },
  addProseMirrorPlugins() {
    const storage = this.storage;
    return [
      new Plugin({
        key: VERSE_KEY,
        props: {
          domParser: new VerseParser(storage, ProseParser.fromSchema(this.editor.schema)),
          clipboardTextParser: (text, context) => (inStanza(context, storage.on) ? pasted(text, context) : NOT_VERSE),
        },
      }),
    ];
  },
});
