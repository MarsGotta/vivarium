// The marks typed or pasted with their signs, «*así*». The signs hold words, as in Markdown: «3 * 4 * 5» is what it says, and
// the library's own rules took its asterisks away.
import { type Mark, markInputRule, markPasteRule } from '@tiptap/core';

/** What a sign holds when it marks: it begins and ends with something other than a space. */
function held(sign: string, end: string, flags = ''): RegExp {
  const char = `\\${sign[0]}`;
  const mark = char.repeat(sign.length);
  return new RegExp(`(?:^|\\s)(${mark}(?!\\s)([^${char}]*[^${char}\\s])${mark})${end}`, flags);
}

/** The mark with its rules for typing and pasting `signs`. */
export function markedBy(mark: Mark, ...signs: string[]): Mark {
  return mark.extend({
    addInputRules() {
      return signs.map((sign) => markInputRule({ find: held(sign, '$'), type: this.type }));
    },
    addPasteRules() {
      return signs.map((sign) => markPasteRule({ find: held(sign, `(?!${`\\${sign[0]}`})`, 'g'), type: this.type }));
    },
  });
}
