// «Guardar en HTML y PDF…» on the phone and the tablet: the folder is chosen in Files, the two files are made by the engine, and
// what could not be is said and may be tried again into the same folder.
import { useCallback, useEffect, useState } from 'react';
import type { OutputsReceipt } from '@engine/bindings';
import type { OutputsResult } from '@ui/rules/publishing/outputs';

import { pickOutputsFolder } from './outputs-folder';
import { outcomeOfCall } from '../../space/reviewed';
import { useStill } from '../../platform/use-still';
import { settled, type ReviewPorts } from '../../editor/part-ports';

export function useOutputs({ space, work, part, saver }: ReviewPorts) {
  const [result, setResult] = useState<OutputsResult | null>(null);
  useEffect(() => setResult(null), [work, part]);
  const still = useStill(`${work}/${part}`);

  /** Writes into `folder`, or into the one chosen before when it is null. */
  const write = useCallback(
    async (folder: string | null): Promise<OutputsResult> => {
      const revision = await settled(saver);
      if (!space || revision === null) return 'outside';
      const out = outcomeOfCall<OutputsReceipt>(() => space.saveOutputs(work, part, revision, folder ?? undefined));
      if (out.kind === 'done') return out.value;
      if (out.kind === 'stale') return 'outside';
      return out.detail === 'inside' ? 'inside' : 'failed';
    },
    [space, work, part, saver],
  );

  /** Asks where, as every press does, starting at the folder of the last time. */
  const save = useCallback(async () => {
    setResult(null);
    let last: string | null = null;
    try {
      last = space?.outputsFolder(work) ?? null;
    } catch {
      last = null;
    }
    const folder = await pickOutputsFolder(last);
    const saved = folder === null ? 'cancelled' : await write(folder);
    if (still()) setResult(saved);
  }, [space, work, still, write]);

  const retry = useCallback(async () => {
    setResult(null);
    const saved = await write(null);
    if (still()) setResult(saved);
  }, [still, write]);

  return { result, save, retry };
}

export type OutputsController = ReturnType<typeof useOutputs>;
