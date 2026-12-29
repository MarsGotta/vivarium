// The «+» of Raíces (P26): the four templates most used, the rest, «En blanco» and the way to edit them; then the name. The root is
// a draft made by the engine as the desktop makes it.
import { markFresh } from '../root/fresh';
import { useState } from 'react';
import { ScrollView, Text, TextInput, View } from 'react-native';
import type { RootView, TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { BLANK, quickAndMore } from '@ui/rules/templates';
import { router } from 'expo-router';

import { useHeldText } from '../lib/held-text';
import { useSpace } from '../lib/space-context';
import { useCatalogue } from '../lib/use-roots';
import { NameDialog } from '../ui/name-dialog';
import { today } from '../model/clock';
import { attempt } from '../model/roots-reads';
import { readSpecies, readTemplates } from '../root/bridge';
import { usePagesSpace } from '../root/use-root';
import { useEngine } from '../lib/use-fresh';
import { roots as copy } from '../model/copy';
import { usePalette, withAlpha } from '../theme/palette';
import { Btn, Group, Row, Sec } from '../ui/kit';
import { SheetHead } from '../ui/sheet';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';

interface Props {
  readonly work: string;
  readonly visible: boolean;
  readonly onClose: () => void;
  readonly onCreated: (rootId: string) => void;
}

/** The kind and the name she is giving the root, and how to leave or make it. */
function useDraft({ work, onClose, onCreated }: Props, fallback: string) {
  const { space } = useSpace();
  const [name, setName] = useHeldText(`new-root:${work}`);
  const [chosen, setChosen] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const leave = () => {
    setName('');
    setFailed(false);
    onClose();
  };
  const create = () => {
    if (!space || !name.trim()) return;
    try {
      const made = JSON.parse(space.createRoot(work, chosen ?? fallback, name.trim(), today())) as RootView;
      markFresh(work, made.summary.id);
      leave();
      onCreated(made.summary.id);
    } catch {
      setFailed(true);
    }
  };
  return { name, setName, type: chosen ?? fallback, choose: setChosen, failed, leave, create };
}

export function NewRoot(props: Props) {
  const p = usePalette();
  const insets = useInsets();
  const templates = useTemplatesOf(props);
  const draft = useDraft(props, quickAndMore(templates.all).quick[0]?.id ?? BLANK);
  /** «Nuevo grupo»: none, choosing the type it goes in (''), or naming it. */
  const [grouping, setGrouping] = useState<string | null>(null);
  const leave = () => (setGrouping(null), draft.leave());
  return (
    <AppModal visible={props.visible} transparent animationType="slide" onRequestClose={leave}>
      <View style={{ flex: 1, justifyContent: 'flex-end', backgroundColor: withAlpha(p.scrimRgb, 0.28) }}>
        <View testID="new-root-sheet" style={{ width: '100%', maxWidth: 600, alignSelf: 'center', maxHeight: '85%', backgroundColor: p.window, borderTopLeftRadius: 14, borderTopRightRadius: 14, paddingBottom: Math.max(insets.bottom, 16), paddingHorizontal: 20 }}>
          <View style={{ alignSelf: 'center', width: 36, height: 5, marginTop: 6, borderRadius: 3, backgroundColor: p.line2 }} />
          <View style={{ marginTop: 12 }}>
            <SheetHead title={es.templates.newRoot} onClose={leave} testID="new-root" />
          </View>
          {grouping === null ? (
            <>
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
              <Kinds draft={draft} templates={templates} work={props.work} group={() => setGrouping('')} />
              {draft.failed ? <Text style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>{es.roots.createFailed}</Text> : null}
              <Btn wide label={copy.create} disabled={!draft.name.trim()} onPress={draft.create} style={{ marginTop: 16 }} testID="new-root-create" />
            </>
          ) : (
            <NewGroup work={props.work} type={grouping} choose={setGrouping} done={() => (setGrouping(null), draft.leave())} />
          )}
        </View>
      </View>
    </AppModal>
  );
}

/** The four most used, then the rest with «En blanco», and the way to edit them. */
function Kinds({ draft, templates, work, group }: { draft: ReturnType<typeof useDraft>; templates: ReturnType<typeof useTemplatesOf>; work: string; group: () => void }) {
  const { quick, more } = quickAndMore(templates.all);
  const edit = () => {
    draft.leave();
    router.push({ pathname: '/plantillas', params: { work } });
  };
  return (
    <ScrollView style={{ flexShrink: 1, marginTop: 14 }} keyboardShouldPersistTaps="handled">
      <Group testID="new-root-kinds">
        {quick.map((one) => (
          <Kind key={one.id} template={one} current={draft.type} choose={draft.choose} />
        ))}
      </Group>
      <Sec>{templates.species ? fill(es.templates.morePlainOf, { species: templates.species }) : es.templates.morePlain}</Sec>
      <Group testID="new-root-more">
        {more.map((one) => (
          <Kind key={one.id} template={one} current={draft.type} choose={draft.choose} />
        ))}
        <Row icon="file" title={es.templates.blank} current={draft.type === BLANK} onPress={() => draft.choose(BLANK)} testID={`new-root-type-${BLANK}`} />
      </Group>
      <Group style={{ marginTop: 10 }}>
        <Row title={es.roots.groupMenu} onPress={group} testID="new-group" />
        <Row title={es.templates.editAll} onPress={edit} testID="edit-templates" />
      </Group>
    </ScrollView>
  );
}

/** As the Mac's menu: first the type the group goes in, then its name. */
function NewGroup({ work, type, choose, done }: { work: string; type: string; choose: (type: string) => void; done: () => void }) {
  const space = usePagesSpace();
  const { catalogue } = useCatalogue();
  const save = (name: string): string | null => {
    try {
      space?.createRootGroup(work, type, name.trim());
      return null;
    } catch {
      return es.roots.groupFailed;
    }
  };
  if (type) return <NameDialog title={es.roots.newGroup} label={es.roots.groupName} from="" confirm={es.roots.createGroup} save={(name) => (name.trim() ? save(name) : es.roots.groupFailed)} close={done} />;
  return (
    <ScrollView style={{ flexShrink: 1, marginTop: 14 }}>
      <Group testID="group-types">
        {(catalogue?.types ?? []).filter((kind) => !kind.unlisted).map((kind) => (
          <Row key={kind.id} icon={kind.icon} title={kind.plural} onPress={() => choose(kind.id)} testID={`group-type-${kind.id}`} />
        ))}
      </Group>
    </ScrollView>
  );
}

function useTemplatesOf({ work, visible }: Props): { all: readonly TemplateView[]; species: string } {
  const space = usePagesSpace();
  return useEngine(() => {
    if (!space || !visible) return { all: [], species: '' };
    return { all: attempt(() => readTemplates(space, work)) ?? [], species: attempt(() => readSpecies(space, work).title) ?? '' };
  }, [space, work, visible]);
}

function Kind({ template, current, choose }: { template: TemplateView; current: string; choose: (id: string) => void }) {
  return <Row icon={template.icon || 'file'} title={template.title} current={template.id === current} onPress={() => choose(template.id)} testID={`new-root-type-${template.id}`} />;
}
