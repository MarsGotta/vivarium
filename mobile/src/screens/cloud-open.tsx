// Under a change of the copy: «Abrir» with what it opens, and «Ver versiones» of a text, as the Mac offers both.
import { es, fill } from '@ui/copy/es';
import { type ChangeRow, type Destination, destinationOf } from '@ui/rules/cloud';
import { router } from 'expo-router';
import { View } from 'react-native';

import { useSpace } from '../lib/space-context';
import { phoneCloud } from '../model/cloud-copy';
import { Btn } from '../ui/kit';

/** Where «Abrir» goes on this device; `versions` opens a text with its versions in front. */
function openChange(row: ChangeRow, to: Destination, versions?: boolean): void {
  if (to.kind === 'voice') router.push('/voz');
  else if (to.kind === 'practice') router.push({ pathname: '/documento', params: { doc: 'guide' } });
  else if (to.kind === 'branch') router.push({ pathname: '/escribir', params: { work: to.workId, part: to.id, title: row.title, ...(versions ? { panel: 'versions' } : {}) } });
  else if (to.kind === 'root') router.push({ pathname: '/raiz', params: { work: to.workId, root: to.id } });
  else if (to.kind === 'entry') router.push('/cuaderno');
  else router.push('/ramas');
}

/** «Abrir la parte», «Abrir la nota», «Abrir Decisiones»: the word is the one of the level of her tree. */
function useOpenLabel(row: ChangeRow, to: Destination): string {
  const { reading } = useSpace();
  if (row.icon === 'gavel') return fill(phoneCloud.openNamed, { name: row.title });
  if (to.kind === 'root') return phoneCloud.openRoot;
  if (to.kind === 'entry') return phoneCloud.openNote;
  const level = to.kind === 'branch' ? reading?.views?.[to.workId]?.nodes.find((node) => node.id === to.id)?.level : undefined;
  if (!level) return es.cloud.change_.open;
  return fill(phoneCloud.openOne, { article: level.gender === 'feminine' ? 'la' : 'el', noun: level.noun });
}

/** Across the sheet on the iPhone; small and at the left in the iPad's column. */
function Actions({ row, to, wide, onClose }: { row: ChangeRow; to: Destination; wide: boolean; onClose: () => void }) {
  const label = useOpenLabel(row, to);
  const go = (versions?: boolean) => {
    onClose();
    openChange(row, to, versions);
  };
  return (
    <View style={wide ? { marginTop: 16, flexDirection: 'row', flexWrap: 'wrap', gap: 8 } : { marginTop: 14, gap: 4 }}>
      <Btn wide={!wide} small={wide} variant="secondary" label={label} onPress={() => go()} testID="cloud-open" />
      {to.kind === 'branch' ? <Btn wide={!wide} small={wide} variant="quiet" label={es.cloud.change_.versions} onPress={() => go(true)} testID="cloud-versions" /> : null}
    </View>
  );
}

export function ChangeActions({ row, wide = false, onClose }: { row: ChangeRow; wide?: boolean; onClose: () => void }) {
  const to = destinationOf(row.path);
  return to ? <Actions row={row} to={to} wide={wide} onClose={onClose} /> : null;
}
