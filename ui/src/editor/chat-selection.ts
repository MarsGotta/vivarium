import { Extension } from '@tiptap/core';
import { heldMark, heldMarkKey } from './held-mark';

export const CHAT_SELECTION = heldMarkKey('vivarium-chat-selection');

/** The passage her question is about, marked while the question is written. */
export const ChatSelection = Extension.create({
  name: 'chatSelection',
  addProseMirrorPlugins: () => [heldMark(CHAT_SELECTION, false)],
});
