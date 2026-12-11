import { PART_2 } from './paths.mjs';
import { makeSpace } from './space.mjs';

export function makeChatSpace() {
  return makeSpace({ additions: [
    ['chat/part-2.md', PART_2],
    ['roots', 'tidewater/roots'],
    ['chat/outline.md', 'tidewater/outline.md'],
  ] });
}
