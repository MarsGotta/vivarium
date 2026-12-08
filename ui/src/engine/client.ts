// The one typed client of the engine: the only place that calls `invoke` or listens to an engine event.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  AddedBranch,
  AddOption,
  ApiError,
  BlockEdit,
  BranchView,
  ErrorCode,
  OutsideChange,
  SaveReceipt,
  SpaceStatus,
  WorkView,
} from './bindings';

const ERROR_CODES: readonly ErrorCode[] = ['notASpace', 'notFound', 'externalEditConflict', 'saveFailed', 'invalid', 'io'];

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

function toEngineError(raw: unknown): EngineError {
  if (isApiError(raw)) return new EngineError(raw.code, raw.detail ?? null);
  return new EngineError('io', raw instanceof Error ? raw.message : String(raw));
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (raw) {
    throw toEngineError(raw);
  }
}

export const client = {
  spaceStatus: () => call<SpaceStatus>('space_status'),
  openWork: (workId: string) => call<WorkView>('open_work', { workId }),
  closeWork: () => call<void>('close_work'),
  openBranch: (workId: string, branchId: string) => call<BranchView>('open_branch', { workId, branchId }),
  // Reads the file as it is now without making it the open one: the version that came from outside.
  peekBranch: (workId: string, branchId: string) => call<BranchView>('peek_branch', { workId, branchId }),
  saveBranch: (workId: string, branchId: string, blocks: readonly BlockEdit[], force: boolean) =>
    call<SaveReceipt>('save_branch', { workId, branchId, blocks, force }),
  addOptions: (workId: string, aroundId: string | null) => call<AddOption[]>('add_options', { workId, aroundId }),
  addBranch: (workId: string, parentId: string, level: string) => call<AddedBranch>('add_branch', { workId, parentId, level }),
  /** Calls `handler` each time the engine sees the open branch change on disk. Returns how to stop. */
  onBranchChangedOutside: (handler: (change: OutsideChange) => void): Promise<() => void> =>
    listen<OutsideChange>('branch-changed-outside', (event) => handler(event.payload)),
};
