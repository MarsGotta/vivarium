// The switch of «Pulir mi voz», which spins in its place while the Mac is told.
import { type PolishRow } from '../team/entries';
import { voiceCopy } from '../../copy/notebook-copy';
import { Switch } from '../../ui/page-parts';
import { WaitMark } from '../../ui/waits';

export function PolishSwitch({ row, busy }: { row: PolishRow; busy: boolean }) {
  return (
    <WaitMark waiting={busy} doing={voiceCopy.polish}>
      <Switch on={row.on} />
    </WaitMark>
  );
}
