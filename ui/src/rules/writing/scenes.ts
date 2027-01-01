// Plain TypeScript, no framework: what the editor and the navigator need to know about scenes.
import type { SceneData, SceneInfo } from '../../engine/bindings';

/** Whether a read-only block holds only a scene marker: a comment that starts `<!-- scene:`. */
export function isSceneMarker(text: string): boolean {
  return /^<!--\s*scene:/.test(text);
}

/** Whether a read-only block is a scene break that carries its marker on the next line. */
export function isBreakWithMarker(text: string): boolean {
  const rows = text.split(/\r?\n/);
  return rows.length > 1 && isSceneMarker(rows.slice(1).join('\n'));
}

/** Whether a read-only block draws as a break: a row of three asterisks, dashes or underscores or more, with or without its marker. */
export function isBreak(text: string): boolean {
  return /^ {0,3}([*_-])([ \t]*\1){2,}[ \t]*$/.test(text) || isBreakWithMarker(text);
}

/** How a change of scene reads in the page, and in what is copied from it. */
export const STARS = '***';

/** Whether a thematic row is a change of scene: asterisks, or any row with a scene's marker. One of dashes only divides the text. */
export function isSceneBreak(text: string): boolean {
  return text.trimStart().startsWith('*') || isBreakWithMarker(text);
}

/** Whether a paragraph says only three asterisks or more, which is how a change of scene is written by hand. */
export function isStars(text: string): boolean {
  return /^\s*\*(\s*\*){2,}\s*$/.test(text);
}

/** The scene a block opens, when it is the break or the marker of one. */
export function sceneOpenedBy(scenes: readonly SceneInfo[], blockId: string): SceneInfo | null {
  return scenes.find((scene) => scene.breakBlock === blockId || (scene.breakBlock === null && scene.markerBlock === blockId)) ?? null;
}

/** The scene a block belongs to, given the blocks of the part in order. */
export function sceneOfBlock(scenes: readonly SceneInfo[], blockIds: readonly string[], blockId: string): SceneInfo | null {
  const opening = new Map<string, number>();
  for (const scene of scenes) {
    if (scene.breakBlock) opening.set(scene.breakBlock, scene.index);
  }
  let current = 0;
  for (const id of blockIds) {
    current = opening.get(id) ?? current;
    if (id === blockId) return scenes.find((scene) => scene.index === current) ?? null;
  }
  return null;
}

/** The names a scene lists as present, as the popover shows them. */
export function presentText(present: readonly string[]): string {
  return present.join(', ');
}

/** What the popover's fields say, as the engine takes it: blank fields say nothing. */
export function sceneData(fields: { when: string; place: string; present: string; kind: string }): SceneData {
  const text = (value: string): string | null => {
    const one = value.split(/\s+/).filter(Boolean).join(' ');
    return one.length > 0 ? one : null;
  };
  return {
    when: text(fields.when),
    place: text(fields.place),
    present: fields.present.split(',').map((name) => name.trim()).filter((name) => name.length > 0),
    kind: text(fields.kind),
  };
}

/** Whether the popover's fields differ from what the scene holds. */
export function sceneChanged(scene: SceneInfo, fields: { when: string; place: string; present: string; kind: string }): boolean {
  const next = sceneData(fields);
  return (
    (next.when ?? null) !== (scene.when ?? null) ||
    (next.place ?? null) !== (scene.place ?? null) ||
    (next.kind ?? null) !== (scene.kind ?? null) ||
    next.present.join('\u0000') !== scene.present.join('\u0000')
  );
}

/** Whether a scene says anything about itself: when, where, who is there or what kind it is. */
export function hasSceneData(scene: Pick<SceneInfo, 'when' | 'place' | 'present' | 'kind'>): boolean {
  return Boolean(scene.when) || Boolean(scene.place) || scene.present.length > 0 || Boolean(scene.kind);
}
