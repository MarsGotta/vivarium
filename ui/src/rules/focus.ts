/** The card of focus mode, as FocoAsistente draws it: 344 wide, 24 from the edge of the window. */
const CARD = 344;
const EDGE = 24;
/** The least air between the text and the card. */
const AIR = 16;

/** Whether the card fits beside a text that ends at `textRight`, without covering a letter of it. */
export function besideFits(textRight: number, window: number): boolean {
  return textRight + AIR + CARD + EDGE <= window;
}

type JKey = Pick<KeyboardEvent, 'code' | 'metaKey' | 'altKey' | 'shiftKey' | 'ctrlKey' | 'isComposing'>;

/** ⇧⌘J: the chat goes to the whole window, and back to the panel. */
export function isWindowKey(event: JKey): boolean {
  return event.code === 'KeyJ' && event.metaKey && event.shiftKey && !event.altKey && !event.ctrlKey && !event.isComposing;
}

/** ⌥⌘J, by the key's place: with Option down, the letter it types is another. */
export function isTalkKey(event: JKey): boolean {
  return event.code === 'KeyJ' && event.metaKey && event.altKey && !event.shiftKey && !event.ctrlKey && !event.isComposing;
}
