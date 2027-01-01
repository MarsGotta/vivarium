// «Ajustes del árbol» (iPhoneAjustesArbol, MovilLibre): what the species of one work decides, with the Mac's words and rules.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { SpeciesView } from '@engine/bindings';
import { readsAs } from '@ui/rules/tree/level-reads';
import { es, fill } from '@ui/copy/es';
import { viewReason } from '@ui/rules/tree/view-reason';
import { viewName, VIEW_ICONS } from '@ui/rules/story/work-views';

import { useWordsOf } from '../../space/use-words-of';
import { useLaunchStep } from '../../platform/launch-step';
import { useTreeSettings, type TreeSettingsState } from './use-tree-settings';
import { library, treeSettingsPage as words, write } from '../../copy/copy';
import { usePalette } from '../../theme/palette';
import { NoticeBar } from '../../ui/board';
import { Choices, type Choice } from '../../ui/choices';
import { Btn, Foot, Group, Row, Sec, prose } from '../../ui/kit';
import { NameDialog } from '../../ui/name-dialog';
import { Dialog, Sheet } from '../../ui/sheet';
import '../../ui/icons';
import { NavBar, PhoneScreen } from '../../ui/phone';
import { LevelRows } from './new-tree/level-rows';
import { titleCap } from '../../ui/title-cap';

const copy = es.treeSettings;

type Open = 'species' | 'numbers' | 'released' | 'goesOut' | 'dash' | 'outline' | 'material';

interface Picking {
  readonly title: string;
  readonly value: string;
  readonly choices: readonly Choice[];
  readonly pick: (id: string) => void;
}

function numberNote(state: TreeSettingsState, species: SpeciesView): string {
  if (species.numbers === 'none') return copy.unnumberedNote;
  const [top] = state.drafts;
  const unit = state.drafts.at(-1);
  if (!top || !unit) return '';
  return fill(state.drafts.length > 1 ? copy.numberedNote : copy.numberedOne, { top: top.singular, unit: unit.singular.toLocaleLowerCase('es') });
}

/** The rows that are one of two: what each offers, and the change a pick makes. */
function pickingOf(open: Open, state: TreeSettingsState, species: SpeciesView): Picking | null {
  const two = (title: string, key: 'numbers' | 'released' | 'goesOut' | 'dash', choices: readonly Choice[]): Picking => {
    const value = species[key];
    return { title, value, choices, pick: (id) => id !== value && state.change({ [key]: id }, { [key]: value }) };
  };
  if (open === 'numbers') return two(copy.numbers, 'numbers', [{ id: '3.2', label: copy.numbered }, { id: 'none', label: copy.unnumbered }]);
  if (open === 'released') return two(es.divisions.released, 'released', [{ id: 'together', label: copy.together, note: copy.togetherNote }, { id: 'installments', label: copy.installments, note: copy.installmentsNote }]);
  if (open === 'goesOut') return two(words.goesOut, 'goesOut', [{ id: 'all', label: copy.all, note: copy.allNote }, { id: 'text', label: copy.text, note: copy.textNote }]);
  if (open === 'dash') return two(copy.dash, 'dash', [{ id: 'list', label: copy.list }, { id: 'dialogue', label: copy.dialogue }]);
  if (open !== 'species') return null;
  const others = species.choices.filter((one) => one.id !== species.id);
  return { title: copy.species, value: species.id, choices: others.map(({ id, name }) => ({ id, label: name })), pick: state.swap };
}

function PickSheet({ picking, note, close }: { picking: Picking; note: string; close: () => void }) {
  const p = usePalette();
  return (
    <Sheet onClose={close} testID="tree-pick" window>
      <Text accessibilityRole="header" style={[prose(), { marginBottom: 12, fontSize: 20, color: p.ink }]}>{picking.title}</Text>
      <Choices testID="pick" value={picking.value} choices={picking.choices} onPick={(id) => (close(), picking.pick(id))} />
      {note ? <Foot>{note}</Foot> : null}
    </Sheet>
  );
}

function Question({ state }: { state: TreeSettingsState }) {
  const p = usePalette();
  const asked = state.question;
  if (!asked) return null;
  return (
    <Dialog onClose={state.closeQuestion} testID="tree-question">
      <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(20)} style={[prose(), { marginBottom: 8, fontSize: 20, color: p.ink }]}>{asked.title}</Text>
      {asked.lines.map((line) => (
        <Text key={line} style={{ marginBottom: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{line}</Text>
      ))}
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', flexWrap: 'wrap', gap: 8, marginTop: 6 }}>
        <Btn small variant="quiet" label={copy.cancel} onPress={state.closeQuestion} testID="question-cancel" />
        <Btn small label={asked.confirm} onPress={() => (state.closeQuestion(), void asked.run())} testID="question-confirm" />
      </View>
    </Dialog>
  );
}

interface Parts {
  readonly state: TreeSettingsState;
  readonly species: SpeciesView;
  readonly show: (open: Open) => void;
}

function Names({ species, show }: Parts) {
  return (
    <>
      <Sec>{words.names}</Sec>
      <Group>
        <Row title={copy.numbers} meta={species.numbers === 'none' ? copy.unnumbered : copy.numbered} chevron="right" onPress={() => show('numbers')} testID="tree-numbers" />
        <Row title={copy.outline} meta={species.outlineName} chevron="right" onPress={() => show('outline')} testID="tree-outline" />
        <Row title={words.materialName} meta={species.materialName} chevron="right" onPress={() => show('material')} testID="tree-material" />
      </Group>
    </>
  );
}

function Rules({ state, species, show }: Parts) {
  const unit = state.drafts.at(-1);
  const together = species.released === 'together';
  const firm = together && unit ? fill(words.firm[unit.gender === 'feminine' ? 'feminine' : 'masculine'], { unit: unit.singular.toLocaleLowerCase('es') }) : undefined;
  return (
    <>
      <Sec>{copy.goesOut}</Sec>
      <Group>
        <Row title={es.divisions.released} {...(firm ? { detail: firm } : {})} meta={together ? copy.together : copy.installments} chevron="right" onPress={() => show('released')} testID="tree-released" />
        <Row title={words.goesOut} {...(species.goesOut === 'all' ? { detail: words.goesOutAll } : {})} meta={species.goesOut === 'all' ? copy.all : copy.text} chevron="right" onPress={() => show('goesOut')} testID="tree-goes-out" />
      </Group>
      <Sec>{words.writing}</Sec>
      <Group>
        <Row title={copy.dash} meta={species.dash === 'dialogue' ? copy.dialogue : copy.list} chevron="right" onPress={() => show('dash')} testID="tree-dash" />
      </Group>
    </>
  );
}

function Views({ state }: { state: TreeSettingsState }) {
  const views = state.views;
  if (!views?.shown.length) return null;
  return (
    <>
      <Sec>{copy.views}</Sec>
      <Group testID="tree-views">
        {views.shown.map((kind) => (
          <Row key={kind} icon={VIEW_ICONS[kind]} title={viewName(kind, views.materialName)} detail={viewReason(kind, views)} />
        ))}
      </Group>
      <Foot>{copy.viewsNote}</Foot>
    </>
  );
}

function Page({ state, species, show }: Parts) {
  const p = usePalette();
  const chosen = species.choices.find((one) => one.id === species.id);
  const unknown = species.own && !chosen;
  const wide = useWindowDimensions().width >= 700;
  return (
    <>
      {state.failed ? <Text accessibilityRole="alert" style={{ marginBottom: 8, fontSize: 15, color: p.warn }}>{state.failed}</Text> : null}
      <Group>
        <Row title={copy.species} meta={chosen?.name ?? species.title} chevron="right" onPress={() => show('species')} testID="tree-species" />
      </Group>
      {unknown ? <Foot>{`${copy.unknown} ${copy.other}.`}</Foot> : null}
      <Sec>{es.divisions.heading}</Sec>
      <LevelRows levels={state.drafts} onChange={state.setDrafts} onCommit={() => state.rename()} onAdd={state.addLevel} onRemove={state.removeLevel} />
      {/* The iPad's board says how the names will read; the iPhone's has no room for it. */}
      {wide ? <Foot>{`${es.levels.reads} ${readsAs(state.drafts)}`}</Foot> : null}
      <Names {...{ state, species, show }} />
      <Rules {...{ state, species, show }} />
      <Views state={state} />
    </>
  );
}

/** The sheet or the question a row opens. */
function Over({ open, state, species, close }: { open: Open | null; state: TreeSettingsState; species: SpeciesView; close: () => void }) {
  if (open === 'outline' || open === 'material') {
    const key = open === 'outline' ? 'outlineName' : 'materialName';
    const from = species[key];
    const save = (name: string) => {
      if (name.trim() && name.trim() !== from) state.change({ [key]: name.trim() }, { [key]: from });
      return null;
    };
    return <NameDialog title={open === 'outline' ? copy.outline : words.materialName} label={open === 'outline' ? copy.outline : copy.materialName} from={from} save={save} close={close} />;
  }
  const picking = open ? pickingOf(open, state, species) : null;
  const note = open === 'numbers' ? numberNote(state, species) : '';
  return picking ? <PickSheet {...{ picking, note, close }} /> : null;
}

export function TreeSettings() {
  const { work = '', from } = useLocalSearchParams<{ work: string; from?: string }>();
  const p = usePalette();
  useWordsOf(work);
  const state = useTreeSettings(work);
  const [open, show] = useState<Open | null>(null);
  const back = from === 'write' ? write.back : library.title;
  // What a launch of the screenshots opens here: a row's sheet, a change of species, a level taken off, two levels of one name.
  const ready = state.species !== null && state.drafts.length > 1;
  useLaunchStep('tree-open', (id) => show(id as Open), ready);
  useLaunchStep('tree-swap', (id) => state.swap(id), ready);
  useLaunchStep('tree-remove', (at) => state.removeLevel(Number(at)), ready);
  useLaunchStep('tree-same', () => state.setDrafts(state.drafts.map((one, at) => (at ? one : { ...state.drafts[1]!, id: one.id }))), ready);
  return (
    <PhoneScreen testID="tree-settings">
      <NavBar back={{ label: back, onPress: () => (router.canGoBack() ? router.back() : router.replace('/biblioteca')) }} title={<Text numberOfLines={1} adjustsFontSizeToFit maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{copy.title}</Text>} />
      <ScrollView keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ padding: 16, paddingBottom: 80, width: '100%', maxWidth: 640, alignSelf: 'center' }}>
        {state.species ? <Page state={state} species={state.species} show={show} /> : null}
      </ScrollView>
      {state.species ? <Over open={open} state={state} species={state.species} close={() => show(null)} /> : null}
      <Question state={state} />
      <NoticeBar notice={state.notice} onDone={state.hush} />
    </PhoneScreen>
  );
}
