// «Insertar» (P20): the blocks a text can take, grouped and named as on the Mac. On the phone two columns of tiles in a sheet; on
// the iPad a card of rows with what is typed to get each one.
import { useState } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { InsertRow } from '@ui/rules/writing/insert';

import { review as words } from '../../copy/copy';
import { phoneMenu, type PhoneInsert } from './insert-model';
import { SearchField } from '../roots/Roots';
import { usePalette, withAlpha } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Group, Row, Sec } from '../../ui/kit';

export interface InsertBodyProps {
  readonly at: PhoneInsert;
  readonly wide: boolean;
  /** The parts «Enlazar a una parte» can lead to, in the order of the tree. */
  readonly parts: readonly { id: string; label: string }[];
  /** A block was chosen; `name` is what she typed when it matched none and she asks for a root called so. */
  readonly onBlock: (id: InsertRow['id'], name: string) => void;
  readonly onPart: (id: string, label: string) => void;
}

function Choice({ row, wide, onPress }: { row: InsertRow; wide: boolean; onPress: () => void }) {
  const p = usePalette();
  return (
    <Pressable
      testID={`insert-${row.id}`}
      accessibilityRole="button"
      accessibilityLabel={row.label}
      accessibilityState={{ disabled: row.off }}
      disabled={row.off}
      onPress={onPress}
      style={[
        { flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: 44, opacity: row.off ? 0.45 : 1 },
        wide ? { paddingHorizontal: 10, borderRadius: 8 } : { flexBasis: '48%', flexGrow: 1, paddingHorizontal: 12, paddingVertical: 8, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` },
      ]}
    >
      <Icon name={row.icon} size={18} color={p.ink2} />
      <Text style={{ flex: 1, fontSize: 15, color: p.ink }}>{row.label}</Text>
      {wide && row.key ? <Text style={{ fontSize: 13, color: p.ink3 }}>{row.key}</Text> : null}
    </Pressable>
  );
}

export function InsertBody({ at, wide, parts, onBlock, onPart }: InsertBodyProps) {
  const p = usePalette();
  const [query, setQuery] = useState('');
  const [linking, setLinking] = useState(false);
  if (linking) {
    return (
      <View testID="insert-parts">
        <Sec first>{es.insert.groups.work}</Sec>
        <Group>
          {parts.map((part) => (
            <Row key={part.id} title={part.label} onPress={() => onPart(part.id, part.label)} testID={`insert-part-${part.id}`} />
          ))}
        </Group>
      </View>
    );
  }
  const menu = phoneMenu(query.trim(), at);
  const choose = (row: InsertRow) => (row.id === 'part' ? setLinking(true) : onBlock(row.id, query.trim()));
  return (
    <View testID="insert-body" style={{ gap: 6 }}>
      <SearchField value={query} onChange={setQuery} placeholder={words.insert.search} />
      {menu.none ? <Text style={{ fontSize: 13, color: p.ink3 }}>{menu.none}</Text> : null}
      {menu.sections.map((section) => (
        <View key={section.title ?? 'found'}>
          {section.title ? <Text accessibilityRole="header" style={{ marginTop: 10, marginBottom: 6, paddingHorizontal: wide ? 10 : 4, fontSize: 12, fontWeight: '600', textTransform: wide ? 'none' : 'uppercase', color: p.ink3 }}>{section.title}</Text> : null}
          <View style={wide ? undefined : { flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
            {section.rows.map((row) => (
              <Choice key={row.id} row={row} wide={wide} onPress={() => choose(row)} />
            ))}
          </View>
        </View>
      ))}
      {menu.needsAi ? <Text style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>{menu.needsAi}</Text> : null}
    </View>
  );
}

/** The iPad's card over the text. */
export function InsertCard({ children, onClose }: { children: React.ReactNode; onClose: () => void }) {
  const p = usePalette();
  return (
    <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center', padding: 24 }}>
      <Pressable accessibilityLabel={words.close} onPress={onClose} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.12) }} />
      <View testID="panel-insert" accessibilityViewIsModal style={{ width: 340, maxHeight: '80%', borderRadius: 14, backgroundColor: p.raised, boxShadow: `0 8px 30px ${withAlpha(p.shadowRgb, 0.22)}` }}>
        <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ padding: 10 }}>
          {children}
        </ScrollView>
      </View>
    </View>
  );
}
