// jsdom has no layout. ProseMirror asks for rectangles when it scrolls a caret into view; an empty answer is enough, because the
// test reads the document and never the picture. Nothing else of the editor is replaced.
const rect = { x: 0, y: 0, width: 0, height: 0, top: 0, left: 0, right: 0, bottom: 0, toJSON: () => ({}) };
Range.prototype.getBoundingClientRect = () => rect as DOMRect;
Range.prototype.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: function* () { /* none */ } }) as unknown as DOMRectList;
document.elementFromPoint = () => null;
