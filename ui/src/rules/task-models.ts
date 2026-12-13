/** What the «Modelos por tarea» selects offer: the aliases the settings take, and what is already set when it is something else. */
export const MODEL_CHOICES: readonly string[] = ['opus', 'sonnet', 'haiku'];
export const EFFORT_CHOICES: readonly ('low' | 'medium' | 'high')[] = ['low', 'medium', 'high'];

/** The value of a select that means «Predeterminado». */
export const BY_DEFAULT = '';

/** The choices of a model select: the aliases, and a name the file holds by hand when it is none of them. */
export function modelOptions(held: string | null): string[] {
  return held && !MODEL_CHOICES.includes(held) ? [...MODEL_CHOICES, held] : [...MODEL_CHOICES];
}

/** What a select holds: nothing when the value is the default one, otherwise the value. */
export function shown(value: string | null, byDefault: string | null): string {
  return value === null || value === byDefault ? BY_DEFAULT : value;
}

/** The value a select has chosen, as the engine takes it: null is the default. */
export function chosen(value: string): string | null {
  return value === BY_DEFAULT ? null : value;
}
