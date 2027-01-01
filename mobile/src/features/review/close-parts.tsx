// The two round buttons of a proposal of the close, and the reason asked when it is rejected.
import { TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';

import { useHeldText } from '../../platform/held-text';
import { close as words } from '../../copy/copy';
import type { Work } from '../../platform/use-wait';
import { usePalette } from '../../theme/palette';
import { WaitButton, WaitIcon } from '../../ui/waits';
import { Pill } from '../../ui/pill';

/** `.vm-yn`: the two round buttons of a proposal, to reject it and to accept it. */
export function Choice({ id, saving, onReject, onAccept }: { id: string; saving: boolean; onReject: () => void; onAccept: Work }) {
  const p = usePalette();
  const button = (name: 'x' | 'check', label: string, work: Work, ok: boolean) => (
    <WaitIcon
      testID={`${ok ? 'accept' : 'reject'}-${id}`}
      name={name}
      size={18}
      color={ok ? p.mossInk : p.ink2}
      label={label}
      disabled={saving}
      work={work}
      style={{ backgroundColor: ok ? p.mossTint : p.sunk }}
    />
  );
  return (
    <View style={{ flexDirection: 'row', gap: 4 }}>
      {button('x', es.cycleClose.reject, onReject, false)}
      {button('check', es.cycleClose.accept, onAccept, true)}
    </View>
  );
}

/** `onReject` says whether the Mac took it. */
export function Reject({ id, saving, onReject, onCancel }: { id: string; saving: boolean; onReject: (reason: string | null) => Promise<boolean>; onCancel: () => void }) {
  const p = usePalette();
  // Held outside the field: the close is a sheet on the iPad and a whole screen on the iPhone, two views a change of width swaps.
  const [reason, setReason] = useHeldText(`close-reason:${id}`);
  return (
    <View style={{ paddingHorizontal: 16, paddingBottom: 12, gap: 8 }}>
      <TextInput
        testID={`reason-${id}`}
        accessibilityLabel={es.cycleClose.reason}
        placeholder={words.reasonPlaceholder}
        placeholderTextColor={p.ink3}
        value={reason}
        onChangeText={setReason}
        multiline
        style={{ minHeight: 44, paddingHorizontal: 12, paddingVertical: 8, borderRadius: 10, backgroundColor: p.sunk, fontSize: 16, color: p.ink }}
      />
      <View style={{ flexDirection: 'row', gap: 6 }}>
        <WaitButton
          small
          variant="secondary"
          label={words.confirmReject}
          doing={words.confirmReject}
          disabled={saving}
          // What she wrote stays while the Mac has not taken it.
          work={async () => void ((await onReject(reason.trim() || null)) && setReason(''))}
          testID={`reject-confirm-${id}`}
        />
        <Pill label={words.cancel} variant="quiet" onPress={onCancel} />
      </View>
    </View>
  );
}
