// «Mencionar»: the roots of the work, by type, to put one's name where the caret is. The name goes in as text, the way the author types
// it; the engine then draws it as a link to the root, as it does on the Mac, because it knows the names of the roots.
import { Text, View } from 'react-native';
import type { RootCatalogue, RootSummary } from '@engine/bindings';

import { review as words } from '../../copy/copy';
import { mentionGroups, mentionText } from './mention-model';
import { usePalette } from '../../theme/palette';
import { Group, Row, Sec } from '../../ui/kit';
import { RowsGaps } from '../../ui/skeletons';

export function MentionBody({ catalogue, unread, onPick }: { catalogue: RootCatalogue | null; /** It was asked for and could not be read. */ unread: boolean; onPick: (text: string, root: RootSummary) => void }) {
  const p = usePalette();
  if (!catalogue && !unread) return <RowsGaps count={6} />;
  if (!catalogue) return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{words.mention.unread}</Text>;
  const groups = mentionGroups(catalogue);
  if (groups.length === 0) return <Text style={{ marginTop: 24, textAlign: 'center', fontSize: 15, color: p.ink3 }}>{words.mention.empty}</Text>;
  return (
    <View testID="mention-body">
      {groups.map((group, index) => (
        <View key={group.title}>
          <Sec first={index === 0}>{group.title}</Sec>
          <Group>
            {group.roots.map((root) => (
              <Row key={root.id} title={root.name} onPress={() => onPick(mentionText(root, catalogue), root)} testID={`mention-${root.id}`} />
            ))}
          </Group>
        </View>
      ))}
    </View>
  );
}
