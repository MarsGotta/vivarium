// «Añadir»: what is found out and who will know it; where, later.
import { useState } from 'react';
import { Text, View } from 'react-native';
import { discoveries as copy } from '@ui/copy/discoveries';
import { READER } from '@ui/rules/story/discoveries';
import { candidates } from '@ui/rules/story/discoveries-panel';

import type { DiscoveryPage } from './discoveries-model';
import type { Save } from './use-discoveries';
import { usePalette } from '../../../theme/palette';
import { Btn, Group, Row, Sec } from '../../../ui/kit';
import { Chips, Link } from './bits';

export function AddDiscovery({ page, onSave, onNewRoot, onCancel }: { page: DiscoveryPage; onSave: (save: Save) => void; onNewRoot: () => void; onCancel: () => void }) {
  const p = usePalette();
  const [what, setWhat] = useState<string | null>(null);
  const [who, setWho] = useState<string | null>(null);
  const people = page.read.readerOnly ? [] : page.people;
  const askable = candidates(page.read.secrets.find((one) => one.id === what), people).map((id) => ({
    id,
    name: id === READER ? copy.reader : (people.find((one) => one.id === id)?.name ?? id),
  }));
  const create = () => {
    if (what && who) onSave({ secret: what, change: { kind: 'add', who, property: copy.property }, said: copy.addedToast });
  };
  return (
    <View testID="discovery-add">
      <Text style={{ fontSize: 15, color: p.ink3 }}>{copy.addDetail}</Text>
      <Sec>{copy.addWhat}</Sec>
      <Group>
        {page.secrets.map((secret) => (
          <Row
            key={secret.id}
            testID={`add-what-${secret.id}`}
            title={secret.name}
            current={what === secret.id}
            onPress={() => {
              setWhat(secret.id);
              setWho(null);
            }}
          />
        ))}
      </Group>
      <Link label={copy.addNewRoot} onPress={onNewRoot} testID="add-new-root" />
      <Sec>{copy.addWho}</Sec>
      <Chips chips={askable} on={who} onPick={setWho} label={copy.addWho} testID="add-who" wrap />
      <Sec>{copy.addWhere}</Sec>
      <Text style={{ marginHorizontal: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.addWhereLater}</Text>
      <View style={{ marginTop: 18, gap: 4 }}>
        <Btn wide label={copy.add} disabled={!what || !who} onPress={create} testID="add-create" style={{ opacity: what && who ? 1 : 0.4 }} />
        <Btn wide variant="quiet" label={copy.cancel} onPress={onCancel} testID="add-cancel" />
      </View>
    </View>
  );
}
