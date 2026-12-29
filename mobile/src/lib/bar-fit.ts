// The bar over a part keeps its name on one line: what does not fit beside it goes into «⋯».
import { useState } from 'react';

/** «Revisar» and «Borrador», in that order, that «⋯» holds once the bar has left them out. */
export const toolsFor = <T extends { readonly id: string }>(tools: readonly T[], dropped: number): readonly T[] =>
  tools.filter((tool) => (tool.id === 'draft' ? dropped >= 1 : dropped >= 2));

/**
 * What the name's room has taken from the bar over a part, after «Marcar como publicada»: «Borrador» goes into «⋯», then «Revisar», and
 * last «Aprobar el …» keeps only its sign. It starts again whenever `key`, what the bar stands in, is another.
 */
export function useBarFit(key: string): { readonly dropped: number; readonly drop: () => void } {
  const [held, setHeld] = useState({ key, dropped: 0 });
  const dropped = held.key === key ? held.dropped : 0;
  return { dropped, drop: () => setHeld({ key, dropped: Math.min(3, dropped + 1) }) };
}
