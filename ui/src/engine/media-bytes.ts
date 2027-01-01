import { EngineError } from './error';

/** The most a file may weigh to be copied in beside a document: the engine's own limit, so a refusal is the same wherever it is made. */
export const MAX_MEDIA_BYTES = 50 * 1024 * 1024;

/** The most a file may weigh to be added as material, which is the engine's limit too. */
export const MAX_MATERIAL_BYTES = 500 * 1024 * 1024;

/**
 * The bytes of a file the author chose or dropped, to be copied in. A file over the limit is refused at once, from its size, before a
 * single byte is read: a film of some gigabytes is never held in memory only to be turned down. The refusal is the engine's («mediaTooBig»),
 * so every place that copies files in says it in the same calm line.
 */
export async function bytesOf(file: File): Promise<Uint8Array> {
  if (file.size > MAX_MEDIA_BYTES) throw new EngineError('mediaTooBig', null);
  return new Uint8Array(await file.arrayBuffer());
}
