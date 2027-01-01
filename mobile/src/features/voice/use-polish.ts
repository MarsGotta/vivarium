// «Pulir mi voz», wherever it is drawn (Tu voz, Ajustes › La IA): the switch as the Mac keeps it, read from the Mac when the screen
// opens, and what she asked of it that waits for the Mac. Pressing it again takes back her change that waits.
import { useCallback, useEffect, useRef, useState } from 'react';
import { es } from '@ui/copy/es';

import { useAi } from '../team/ai-context';
import { polishCall, polishPress, polishRow, type PolishRow } from '../team/entries';

export function usePolish(known: boolean, onChanged: () => void, pressAtLaunch = false): { readonly row: PolishRow; readonly press: () => Promise<void>; /** The Mac is being told. */ readonly busy: boolean } {
  const { standing, queue, client, refresh, onSent } = useAi();
  const row = polishRow(known, queue, standing);
  // How the Mac keeps it is read when the screen opens, and the phone keeps the answer.
  useEffect(() => {
    if (standing === 'ready' && client) void client.ask(polishCall(null), false).then(onChanged);
  }, [standing, client, onChanged]);
  useEffect(() => onSent((sent) => (sent.conversationId === 'polish' ? onChanged() : undefined)), [onSent, onChanged]);
  const telling = useRef(false);
  const [busy, setBusy] = useState(false);
  const [unsent, setUnsent] = useState(false);
  const press = useCallback(async () => {
    // A second press while the Mac is told would ask for the same again.
    if (!client || !row.enabled || telling.current) return;
    telling.current = true;
    setBusy(true);
    setUnsent(false);
    try {
      const next = polishPress(row);
      if (next.kind === 'discard') client.discard(next.id);
      else await client.submit(polishCall(next.polish), '');
    } catch {
      // The queue of the device took nothing.
      setUnsent(true);
    } finally {
      telling.current = false;
      setBusy(false);
      refresh();
      onChanged();
    }
  }, [client, row, refresh, onChanged]);
  const pressed = useRef(false);
  useEffect(() => {
    // A launch presses once the switch can be pressed: the Mac is known once the hub has read it.
    if (!pressAtLaunch || pressed.current || !client || !row.enabled) return;
    pressed.current = true;
    void press();
  }, [pressAtLaunch, client, row.enabled, press]);
  return { row: unsent ? { ...row, note: es.chat.sendError } : row, press, busy };
}
