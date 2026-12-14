/** What the selects of «Qué modelo hace cada tarea» offer: who runs the task on its own model, the aliases of Claude's
 * models, Codex where it can run the task, and a name the file holds by hand when it is none of them. */
export const MODEL_CHOICES: readonly string[] = ['claude', 'opus', 'sonnet', 'haiku'];
export const EFFORT_CHOICES: readonly ('low' | 'medium' | 'high')[] = ['low', 'medium', 'high'];

/** The value of a select that means «Predeterminado». */
export const BY_DEFAULT = '';

/** The choices of a model select: Claude and its aliases, Codex when the task offers it, and what the file holds by hand. */
export function modelOptions(held: string | null, codex: boolean): string[] {
  const options = codex ? [...MODEL_CHOICES, 'codex'] : [...MODEL_CHOICES];
  return held && !options.includes(held) ? [...options, held] : options;
}

/** What a select holds: nothing when the value is the default one, otherwise the value. */
export function shown(value: string | null, byDefault: string | null): string {
  return value === null || value === byDefault ? BY_DEFAULT : value;
}

/** The value a select has chosen, as the engine takes it: null is the default. */
export function chosen(value: string): string | null {
  return value === BY_DEFAULT ? null : value;
}
