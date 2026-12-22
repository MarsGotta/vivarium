// «Añadir» on Raíces: a draft of one of the kit's types, made by the engine as the desktop makes it, with the desktop's words.
import { useState } from 'react';
import { ScrollView, Text, TextInput, View } from 'react-native';
import type { RootType, RootView } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useHeldText } from '../lib/held-text';
import { useSpace } from '../lib/space-context';
import { today } from '../model/clock';
import { roots as copy } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Btn, Group, Row } from '../ui/kit';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

interface Props {
  readonly work: string;
  readonly types: readonly RootType[];
  readonly visible: boolean;
  readonly onClose: () => void;
  readonly onCreated: (rootId: string) => void;
}

/** The kind and the name she is giving the root, and how to leave or make it. */
function useDraft({ work, types, onClose, onCreated }: Props) {
  const { space } = useSpace();
  const [name, setName] = useHeldText(`new-root:${work}`);
  const [chosen, setChosen] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const type = types.find((item) => item.id === chosen) ?? types[0];
  const leave = () => {
    setName('');
    setFailed(false);
    onClose();
  };
  const create = () => {
    if (!space || !type || !name.trim()) return;
    try {
      const made = JSON.parse(space.createRoot(work, type.id, name.trim(), today())) as RootView;
      leave();
      onCreated(made.summary.id);
    } catch {
      setFailed(true);
    }
  };
  return { name, setName, type, choose: setChosen, failed, leave, create };
}

export function NewRoot(props: Props) {
  const p = usePalette();
  const insets = useInsets();
  const draft = useDraft(props);
  return (
    <AppModal visible={props.visible} transparent animationType="slide" onRequestClose={draft.leave}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.scrimRgb, 0.28) }}>
        <View testID="new-root-sheet" style={{ maxHeight: '85%', backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}>
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <Text accessibilityRole="header" style={{ marginTop: 18, fontSize: 17, fontWeight: '600', textAlign: 'center', color: p.ink }}>
            {es.roots.menu}
          </Text>
          <TextInput
            testID="new-root-name"
            accessibilityLabel={es.roots.name}
            placeholder={es.roots.name}
            placeholderTextColor={p.ink3}
            value={draft.name}
            onChangeText={draft.setName}
            onSubmitEditing={draft.create}
            returnKeyType="done"
            style={{ marginTop: 14, padding: 12, borderRadius: 12, backgroundColor: p.raised, fontSize: 16, color: p.ink }}
          />
          <Text style={{ marginTop: 14, marginBottom: 6, marginHorizontal: 4, fontSize: 13, color: p.ink3, textTransform: 'uppercase' }}>{es.roots.kitLabel}</Text>
          <ScrollView style={{ flexShrink: 1 }} keyboardShouldPersistTaps="handled">
            <Group>
              {props.types.map((type) => (
                <Row key={type.id} icon={type.icon} title={type.label} current={type.id === draft.type?.id} onPress={() => draft.choose(type.id)} testID={`new-root-type-${type.id}`} />
              ))}
            </Group>
          </ScrollView>
          {draft.failed ? <Text style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>{es.roots.createFailed}</Text> : null}
          <Btn wide label={copy.create} disabled={!draft.name.trim()} onPress={draft.create} style={{ marginTop: 16 }} testID="new-root-create" />
          <Btn wide variant="quiet" label={copy.cancel} onPress={draft.leave} style={{ marginTop: 6 }} testID="new-root-cancel" />
        </View>
      </View>
    </AppModal>
  );
}
