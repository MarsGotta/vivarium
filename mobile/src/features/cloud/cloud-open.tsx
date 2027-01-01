// Under a change of the copy: «Abrir» with what it opens, and «Ver versiones» of a text, as the Mac offers both.
import { es } from '@ui/copy/es';
import { type ChangeRow, type Destination, destinationOf, openWords } from '@ui/rules/cloud/cloud';
import { router } from 'expo-router';
import { View } from 'react-native';

import { openPart, openRoot } from '../../space/routes';
import { Btn } from '../../ui/kit';

/** Where «Abrir» goes on this device; `versions` opens a text with its versions in front. */
function openChange(row: ChangeRow, to: Destination, versions?: boolean): void {
  if (to.kind === 'voice') router.push('/voz');
  else if (to.kind === 'practice') router.push({ pathname: '/documento', params: { doc: 'guide' } });
  else if (to.kind === 'branch') openPart(to.workId, to.id, row.title, versions ? 'versions' : undefined);
  else if (to.kind === 'root') openRoot(to.workId, to.id);
  else if (to.kind === 'entry') router.push('/cuaderno');
  else router.push('/ramas');
}

/** Across the sheet on the iPhone; small and at the left in the iPad's column. */
function Actions({ row, to, wide, onClose }: { row: ChangeRow; to: Destination; wide: boolean; onClose: () => void }) {
  const go = (versions?: boolean) => {
    onClose();
    openChange(row, to, versions);
  };
  return (
    <View style={wide ? { marginTop: 16, flexDirection: 'row', flexWrap: 'wrap', gap: 8 } : { marginTop: 14, gap: 4 }}>
      <Btn wide={!wide} small={wide} variant="secondary" label={openWords(row)} onPress={() => go()} testID="cloud-open" />
      {to.kind === 'branch' ? <Btn wide={!wide} small={wide} variant="quiet" label={es.cloud.change_.versions} onPress={() => go(true)} testID="cloud-versions" /> : null}
    </View>
  );
}

export function ChangeActions({ row, wide = false, onClose }: { row: ChangeRow; wide?: boolean; onClose: () => void }) {
  const to = destinationOf(row.path);
  return to ? <Actions row={row} to={to} wide={wide} onClose={onClose} /> : null;
}
