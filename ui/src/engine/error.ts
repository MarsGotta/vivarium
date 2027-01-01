// What the engine refuses, with the stable code the interface switches on.
import type { ApiError, ErrorCode } from './bindings';

const ERROR_CODES: readonly ErrorCode[] = ['notASpace', 'notFound', 'externalEditConflict', 'saveFailed', 'staleComment', 'folderTaken', 'locked', 'busy', 'invalid', 'io', 'mediaHeic', 'mediaUnsupported', 'mediaTooBig'];

/** What the engine refused, with the stable code the interface switches on. */
export class EngineError extends Error {
  constructor(
    readonly code: ErrorCode,
    readonly detail: string | null,
  ) {
    super(detail ? `${code}: ${detail}` : code);
    this.name = 'EngineError';
  }
}

function isApiError(value: unknown): value is ApiError {
  if (typeof value !== 'object' || value === null || !('code' in value)) return false;
  return ERROR_CODES.includes((value as { code: ErrorCode }).code);
}

export function toEngineError(raw: unknown): EngineError {
  if (isApiError(raw)) return new EngineError(raw.code, raw.detail ?? null);
  return new EngineError('io', raw instanceof Error ? raw.message : String(raw));
}
