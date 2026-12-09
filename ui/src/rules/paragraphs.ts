// Plain TypeScript, no framework: prose as the paragraphs a screen shows.

/** The paragraphs of a prose: blank lines separate them, and a line break inside one is a space. */
export function paragraphsOf(text: string): string[] {
  return text
    .split(/\n[ \t]*\n/)
    .map((paragraph) => paragraph.replace(/\s*\n\s*/g, ' ').trim())
    .filter((paragraph) => paragraph !== '');
}
