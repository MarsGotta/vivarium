// The switch of «Pulir mi voz», which spins in its place while the Mac is told.
import { type PolishRow } from '../model/entries';
import { voiceCopy } from '../model/notebook-copy';
import { Switch } from '../ui/page';
import { WaitMark } from '../ui/waits';

export function PolishSwitch({ row, busy }: { row: PolishRow; busy: boolean }) {
  return (
    <WaitMark waiting={busy} doing={voiceCopy.polish}>
      <Switch on={row.on} />
    </WaitMark>
  );
}
