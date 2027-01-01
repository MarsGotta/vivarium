// What a free work is asked besides its name (NuevoArbolLibre, MovilLibre): how it divides, in her words, and how it comes out,
// each as a turn of the conversation.
import { useState } from 'react';
import { View } from 'react-native';
import type { KitChoice } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { DIVISIONS, divisionLevels, type Division } from '@ui/rules/tree/divisions';
import { level, type LevelDraft } from '@ui/rules/tree/level-form';
import { readsAs } from '@ui/rules/tree/level-reads';

import type { NewTreeController } from './use-new-tree';
import { Chip } from '../../../ui/board';
import { Foot } from '../../../ui/kit';
import { newTreeWords } from '../../../copy/new-tree-copy';
import { Bubble } from './new-tree-parts';
import { LevelRows } from './level-rows';

const words = es.divisions;

/** The division whose names the levels still have; any other are her words. */
function divisionOf(levels: readonly { readonly singular: string }[]): Division {
  const names = levels.map((one) => one.singular).join('/');
  return DIVISIONS.find((way) => divisionLevels(way).map((one) => one.singular).join('/') === names) ?? 'own';
}

export function FreeTree({ ctl, kit }: { ctl: NewTreeController; kit: KitChoice }) {
  const held = ctl.draft?.details.levels ?? [];
  const [typed, setTyped] = useState<readonly LevelDraft[] | null>(null);
  const [own, setOwn] = useState(false);
  const rows = typed ?? held.map((one) => ({ ...one, proposed: one.singular === '' }));
  const change = (next: readonly LevelDraft[]) => {
    setTyped(next);
    ctl.divide(next);
  };
  const way = own ? 'own' : divisionOf(rows);
  const divide = (next: Division) => {
    setOwn(next === 'own');
    change(divisionLevels(next));
  };
  return (
    <View testID="tree-free" style={{ marginBottom: 12 }}>
      <Bubble>{newTreeWords.divideAsk}</Bubble>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginBottom: 10 }}>
        {DIVISIONS.map((each) => (
          <Chip key={each} testID={`division-${each}`} label={words[each]} on={way === each} onPress={() => divide(each)} />
        ))}
      </View>
      <LevelRows key={way} levels={rows} focus={own} addLabel={words.addLevel} onChange={change} onAdd={() => change([level(), ...rows])} onRemove={(at) => change(rows.filter((_, place) => place !== at))} />
      <Foot>{`${es.levels.reads} ${readsAs(rows)}`}</Foot>
      <Bubble>{newTreeWords.releaseAsk}</Bubble>
      <View testID="tree-released" accessibilityRole="radiogroup" accessibilityLabel={words.released} style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
        {kit.forms.map((form) => (
          <Chip key={form.id} testID={`tree-released-${form.id}`} label={form.label} on={ctl.draft?.details.form === form.id} onPress={() => ctl.chooseForm(kit.id, form.id)} />
        ))}
      </View>
    </View>
  );
}
