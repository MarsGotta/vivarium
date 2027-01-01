// Where the card of a waiting draft stands in the text. It needs no window: a document of the editor's library is enough.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { Schema } = await import('../../../ui/node_modules/@tiptap/pm/dist/model/index.js');
const { draftWidget } = await import('../../../ui/src/editor/draft-slot.ts');
const { BLOCK_ID } = await import('../../../ui/src/rules/writing/blocks.ts');

const schema = new Schema({
  nodes: {
    doc: { content: 'block+' },
    paragraph: { group: 'block', content: 'text*', attrs: { [BLOCK_ID]: { default: null } } },
    bulletList: { group: 'block', content: 'listItem+', attrs: { [BLOCK_ID]: { default: null } } },
    listItem: { content: 'paragraph' },
    text: {},
  },
});
const words = (id, text) => schema.node('paragraph', { [BLOCK_ID]: id }, [schema.text(text)]);
const list = schema.node('bulletList', { [BLOCK_ID]: 'b1' }, [schema.node('listItem', null, [words(null, 'Nora espera.')])]);
const doc = schema.node('doc', null, [list, words('b2', 'Theo calla.')]);

const drawnAt = (blockId, offset) => draftWidget(doc, {}, { blockId, offset }, false).find()[0].from;

test('a draft next to a list is drawn after it, though its offset falls in the middle of its words', () => {
  assert.equal(drawnAt('b1', 0), 0);
  assert.equal(drawnAt('b1', 4), list.nodeSize);
  assert.equal(drawnAt('b1', list.content.size), list.nodeSize);
});

test('a draft inside a paragraph is drawn at its offset, and after it from its end on', () => {
  const end = 'Theo calla.'.length;
  assert.equal(drawnAt('b2', 0), list.nodeSize);
  assert.equal(drawnAt('b2', 4), list.nodeSize + 1 + 4);
  assert.equal(drawnAt('b2', end), doc.content.size);
  assert.equal(drawnAt('b2', end + 3), doc.content.size);
});
