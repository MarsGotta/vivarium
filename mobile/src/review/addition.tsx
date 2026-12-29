// The card of «Añadir a una raíz»: which root, then how it is kept, or a new one. A sheet on the phone, a card on the iPad.
import { useState } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import type { AdditionAs, AdditionRoot, RootCatalogue, RootType } from '@engine/bindings';
import { addToRoot as copy } from '../../../ui/src/copy/add-to-root';
import { agree, fill } from '../../../ui/src/copy/es';
import { choices, isName, knowersAt, matching, movesLine, proposed, reachedChange, type KeepChoice } from '../../../ui/src/rules/add-to-root';

import { review as words } from '../model/copy';
import { useSpace } from '../lib/space-context';
import { SearchField } from '../screens/Roots';
import { usePalette, withAlpha } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { AppModal } from '../ui/modal';
import { Switch } from '../ui/page';
import { Btn, Card, Foot, Group, IconButton, Row, Sec } from '../ui/kit';
import type { Gender } from '@engine/bindings';
import { PhoneSheet } from './frame';
import type { AdditionController, Asked } from './use-addition';
import { ByFirstLine } from '../ui/first-line';

interface StepProps {
  readonly ctl: AdditionController;
  readonly asked: Asked;
  readonly types: readonly RootType[];
  readonly gender: Gender;
}

/** A serif field for the words that are kept. */
function Field({ value, onChange, label, testID, serif }: { value: string; onChange: (text: string) => void; label: string; testID: string; serif?: boolean }) {
  const p = usePalette();
  return (
    <TextInput
      testID={testID}
      accessibilityLabel={label}
      value={value}
      onChangeText={onChange}
      multiline={serif}
      style={{ minHeight: 48, paddingHorizontal: 16, paddingVertical: 12, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}`, fontSize: serif ? 17 : 16, fontFamily: serif ? 'Newsreader' : undefined, color: p.ink }}
    />
  );
}

/** One of several, as a radio row with what it means under it. */
function Radio({ on, label, help, onPress, testID }: { on: boolean; label: string; help?: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="radio" accessibilityLabel={help ? `${label}. ${help}` : label} accessibilityState={{ checked: on }} onPress={onPress} style={{ flexDirection: 'row', gap: 12, alignItems: 'center', minHeight: 48, paddingHorizontal: 16, paddingVertical: 10 }}>
      <ByFirstLine line={22}>
        <View style={{ width: 22, height: 22, borderRadius: 11, borderWidth: on ? 7 : 1.5, borderColor: on ? p.moss : p.line2, backgroundColor: p.raised }} />
      </ByFirstLine>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 16, color: p.ink }}>{label}</Text>
        {help ? <Text style={{ fontSize: 13, color: p.ink3 }}>{help}</Text> : null}
      </View>
    </Pressable>
  );
}

/** A row that says what is chosen and opens the others under it. */
function Picker({ label, value, options, onPick, testID }: { label: string; value: string; options: readonly { id: string; label: string }[]; onPick: (id: string) => void; testID: string }) {
  const [open, setOpen] = useState(false);
  return (
    <View>
      <Row title={label} meta={options.find((option) => option.id === value)?.label} chevron="down" onPress={() => setOpen(!open)} testID={testID} />
      {open
        ? options.map((option) => (
            <Radio key={option.id} on={option.id === value} label={option.label} testID={`${testID}-${option.id}`} onPress={() => (onPick(option.id), setOpen(false))} />
          ))
        : null}
    </View>
  );
}

function Chip({ on, label, icon, onPress, testID }: { on: boolean; label: string; icon: string; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={label} accessibilityState={{ selected: on }} onPress={onPress} style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 44, paddingHorizontal: 14, borderRadius: 22, backgroundColor: on ? p.mossTint : p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <Icon name={icon} size={15} color={on ? p.mossInk : p.ink2} />
      <Text style={{ fontSize: 15, fontWeight: on ? '600' : '400', color: on ? p.mossInk : p.ink }}>{label}</Text>
    </Pressable>
  );
}

const typeOf = (types: readonly RootType[], root: AdditionRoot) => types.find((type) => type.id === root.typeId);

function Choose({ ctl, asked, types }: StepProps) {
  const [query, setQuery] = useState('');
  const { roots, near, recent } = asked.options;
  const of = (ids: readonly string[]) => ids.flatMap((id) => roots.filter((root) => root.id === id));
  const nearby = of(near);
  const used = of(recent).filter((root) => !near.includes(root.id));
  const lists = query.trim()
    ? [{ label: copy.results, roots: matching(roots, query.trim()) }]
    : nearby.length || used.length
      ? [{ label: copy.near, roots: nearby }, { label: copy.recent, roots: used }]
      : [{ label: copy.results, roots }];
  const found = lists.some((list) => list.roots.length > 0);
  return (
    <View testID="add-choose" style={{ gap: 10 }}>
      <SearchField value={query} onChange={setQuery} placeholder={copy.search} />
      {lists.filter((list) => list.roots.length > 0).map((list) => (
        <View key={list.label}>
          <Sec first>{list.label}</Sec>
          <Group>
            {list.roots.map((root) => (
              <Row key={root.id} icon={typeOf(types, root)?.icon ?? 'network'} title={root.name} meta={typeOf(types, root)?.label} onPress={() => ctl.choose(root)} testID={`add-root-${root.id}`} />
            ))}
          </Group>
        </View>
      ))}
      {found ? null : <Foot>{copy.none}</Foot>}
      <Group>
        <Row icon="plus" title={query.trim() && !found ? fill(copy.createNamed, { name: query.trim() }) : copy.createNew} onPress={() => ctl.newRoot(query.trim())} testID="add-create" />
      </Group>
    </View>
  );
}

/** What each way of keeping the words is called. */
function labelsOf({ options, step }: Asked): Record<KeepChoice, { label: string; help?: string }> {
  const target = step.name === 'keep' ? step.target : null;
  const count = options.occurrences;
  const times = count === 1 ? copy.times.one : fill(copy.times.many, { count: String(count) });
  return {
    learns: { label: target?.learns ?? '' },
    together: { label: target?.together ?? '' },
    alias: { label: copy.alias, help: count ? fill(copy.aliasHelp, { count: times }) : copy.aliasHelpPlain },
    field: { label: copy.field },
    quote: { label: copy.quote, help: copy.quoteHelp },
  };
}

/** The field last chosen for each type of root, while the app runs. */
const lastField = new Map<string, string>();

/** What she has chosen in the second step, with the desktop's proposals to start from. */
function useKeep(asked: Asked & { step: { name: 'keep' } }) {
  const { root, target, at } = asked.step;
  const knowers = knowersAt(target.knowers, at);
  const said = asked.source.words;
  const offered = choices(target, said, false);
  const fields = target.fields;
  const named = knowers.find((one) => [one.name, ...one.aliases, one.name.split(' ')[0] ?? ''].some((name) => name && said.includes(name)));
  const [choice, setChoice] = useState<KeepChoice>(proposed(offered, false));
  // The one used last for this type, else the first that says nothing yet.
  const [field, setField] = useState((fields.find((one) => one.key === lastField.get(root.typeId)) ?? fields.find((one) => !one.value) ?? fields[0])?.key ?? '');
  const [who, setWho] = useState((named ?? knowers[0])?.id ?? '');
  const [suspects, setSuspects] = useState(false);
  const [text, setText] = useState(said);
  const keep = (): AdditionAs =>
    choice === 'learns' ? { kind: 'learns', who, suspects } : choice === 'field' ? { kind: 'field', key: field } : { kind: choice };
  /** The words as they are, unless she summed them up as a fact of the sheet. */
  const kept = () => (choice === 'field' ? text.trim() : said);
  /** «Lo tenías previsto en … Pasa a …», and the moment that is kept when it happens here. */
  const moves = movesLine(at, root.id, who, suspects);
  const reached = () => (choice === 'learns' ? reachedChange(at, root.id, { who, suspects, quote: said }) : null);
  return { offered, fields, choice, setChoice, field, setField, who, setWho, suspects, setSuspects, text, setText, keep, kept, moves, reached, knowers, root };
}

type KeepState = ReturnType<typeof useKeep>;

function KeepOptions({ state }: { state: KeepState }) {
  if (state.choice === 'field') {
    return <Picker label={copy.fieldLabel} value={state.field} options={state.fields.map((one) => ({ id: one.key, label: one.label }))} onPick={state.setField} testID="add-field" />;
  }
  return (
    <>
      <Picker label={copy.who} value={state.who} options={state.knowers.map((one) => ({ id: one.id, label: one.name }))} onPick={state.setWho} testID="add-who" />
      <Picker label={copy.certainty} value={state.suspects ? 'suspects' : 'knows'} options={[{ id: 'knows', label: copy.knows }, { id: 'suspects', label: copy.suspects }]} onPick={(id) => state.setSuspects(id === 'suspects')} testID="add-certainty" />
    </>
  );
}

/** Whether the work open here comes out together, where a text is approved and not published. */
function useTogether(): boolean {
  const { reading, current } = useSpace();
  return current ? reading?.views[current.id]?.installments === false : false;
}

/** What is said of where the words come from, as the work's release has it. */
function sourceWords(draft: boolean, together: boolean) {
  if (draft) return together ? copy.fromDraftTogether : copy.fromDraft;
  return together ? copy.fromApproved : copy.fromPublished;
}

function sourceLine({ options }: Asked, gender: Gender, together: boolean): string {
  if (!options.source) return '';
  return fill(agree(sourceWords(options.draft, together), gender), { label: options.source });
}

function Keep({ ctl, asked, gender }: StepProps & { asked: Asked & { step: { name: 'keep' } } }) {
  const state = useKeep(asked);
  const together = useTogether();
  const labels = labelsOf(asked);
  const { choice, root } = state;
  if (asked.conflict) return <Taken ctl={ctl} asked={asked} state={state} />;
  const foot = choice === 'learns' ? state.moves || fill(copy.learnsSince, { label: asked.options.source ?? '' }) : choice === 'alias' ? '' : sourceLine(asked, gender, together);
  const add = (openIt: boolean) => {
    if (choice === 'field') lastField.set(root.typeId, state.field);
    const reached = state.reached();
    if (reached) ctl.reach(reached, openIt);
    else ctl.add(state.keep(), state.kept(), openIt);
  };
  return (
    <View testID="add-keep" style={{ flexGrow: 1, gap: 6 }}>
      <Sec first>{copy.keepAs}</Sec>
      <Group>
        {state.offered.map((one) => (
          <View key={one}>
            <Radio on={choice === one} label={labels[one].label} help={labels[one].help} onPress={() => state.setChoice(one)} testID={`add-as-${one}`} />
            {choice === one && (one === 'field' || one === 'learns') ? <KeepOptions state={state} /> : null}
          </View>
        ))}
      </Group>
      {choice === 'field' ? (
        <View>
          <Sec>{copy.text}</Sec>
          <Field value={state.text} onChange={state.setText} label={copy.text} testID="add-text" serif />
        </View>
      ) : null}
      <Foot>{[foot, choice === 'field' ? copy.textHelp : ''].filter(Boolean).join(' ')}</Foot>
      {ctl.failed ? <Foot>{copy.failed}</Foot> : null}
      <View style={{ flex: 1 }} />
      <Btn wide label={choice === 'alias' ? copy.addAlias : copy.add} onPress={() => add(false)} testID="add-do" />
      {choice === 'field' || choice === 'quote' ? <Btn wide variant="quiet" label={copy.addAndOpen} onPress={() => add(true)} testID="add-open" /> : null}
    </View>
  );
}

/** The sheet says something else: the two side by side, and nothing is written over without asking. */
function Taken({ ctl, asked, state }: { ctl: AdditionController; asked: Asked; state: KeepState }) {
  const taken = asked.conflict!;
  const [answer, setAnswer] = useState<'comment' | 'since' | 'replace'>('comment');
  const p = usePalette();
  const said = (title: string, value: string) => (
    <Card>
      <Text style={{ fontSize: 13, color: p.ink3 }}>{title}</Text>
      <Text style={{ fontSize: 16, color: p.ink }}>{value}</Text>
    </Card>
  );
  return (
    <View testID="add-conflict" style={{ flexGrow: 1, gap: 8 }}>
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{fill(copy.taken, { field: taken.field })}</Text>
      {said(copy.inSheet, [taken.existing, taken.existingFrom].filter(Boolean).join(' · '))}
      {said(copy.inText, [state.text, asked.options.source].filter(Boolean).join(' · '))}
      <Group>
        <Radio on={answer === 'comment'} label={copy.keepSheet} onPress={() => setAnswer('comment')} testID="add-answer-comment" />
        {taken.since ? (
          <Radio on={answer === 'since'} label={fill(copy.changesFrom, { label: taken.since })} help={fill(copy.changesFromHelp, { value: taken.existing })} onPress={() => setAnswer('since')} testID="add-answer-since" />
        ) : null}
        <Radio on={answer === 'replace'} label={copy.changeSheet} help={copy.changeSheetHelp} onPress={() => setAnswer('replace')} testID="add-answer-replace" />
      </Group>
      <View style={{ flex: 1 }} />
      <Btn wide label={copy.next} onPress={() => (answer === 'comment' ? ctl.comment() : ctl.add(state.keep(), state.kept(), false, answer))} testID="add-next" />
      <Btn wide variant="quiet" label={copy.cancel} onPress={ctl.close} testID="add-cancel" />
    </View>
  );
}

function NewRoot({ ctl, asked, types, typed }: StepProps & { typed: string }) {
  const p = usePalette();
  const [name, setName] = useState(typed);
  const [kind, setKind] = useState(types[0]?.id ?? '');
  const [alias, setAlias] = useState(true);
  const said = asked.source.words;
  const { occurrences, source, draft } = asked.options;
  // Only a short name that is not the root's own can become another of them.
  const offersAlias = isName(said, false) && said.toLocaleLowerCase('es') !== name.trim().toLocaleLowerCase('es');
  const times = occurrences === 1 ? copy.times.one : fill(copy.times.many, { count: String(occurrences) });
  const create = (openIt: boolean) => ctl.create(name, kind, offersAlias && alias, openIt);
  return (
    <View testID="add-new" style={{ flexGrow: 1, gap: 6 }}>
      <Sec first>{copy.name}</Sec>
      <Field value={name} onChange={setName} label={copy.name} testID="add-name" />
      <Sec>{copy.kind}</Sec>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6 }}>
        {types.map((type) => (
          <Chip key={type.id} on={kind === type.id} label={type.label} icon={type.icon} onPress={() => setKind(type.id)} testID={`add-type-${type.id}`} />
        ))}
      </View>
      {offersAlias ? (
        <View style={{ marginTop: 14, flexDirection: 'row', alignItems: 'center', gap: 12, padding: 16, borderRadius: 12, backgroundColor: p.raised }}>
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 16, color: p.ink }}>{fill(copy.recognise, { words: said })}</Text>
            {occurrences ? <Text style={{ fontSize: 13, color: p.ink3 }}>{fill(copy.recogniseHelp, { count: times })}</Text> : null}
          </View>
          <Pressable testID="add-alias" accessibilityRole="switch" accessibilityLabel={fill(copy.recognise, { words: said })} accessibilityState={{ checked: alias }} onPress={() => setAlias(!alias)} style={{ minHeight: 44, justifyContent: 'center' }}>
            <Switch on={alias} />
          </Pressable>
        </View>
      ) : null}
      {source ? <Foot>{fill(draft ? copy.bornDraft : copy.bornFirm, { label: source })}</Foot> : null}
      {ctl.failed ? <Foot>{copy.failed}</Foot> : null}
      <View style={{ flex: 1 }} />
      <Btn wide label={copy.create} disabled={!name.trim()} onPress={() => create(false)} testID="add-make" />
      <Btn wide variant="quiet" label={copy.createAndOpen} disabled={!name.trim()} onPress={() => create(true)} testID="add-make-open" />
    </View>
  );
}

/** The words she selected, over what she does with them. */
function Quote({ words: said }: { words: string }) {
  const p = usePalette();
  return (
    <Text numberOfLines={3} style={{ padding: 14, marginBottom: 10, borderRadius: 12, backgroundColor: p.sunk, fontFamily: 'Newsreader', fontSize: 16, color: p.ink2 }}>
      {said}
    </Text>
  );
}

export function AdditionBody(props: StepProps) {
  const { ctl, asked } = props;
  const p = usePalette();
  const step = asked.step;
  if (step.name === 'saved') {
    const saved = asked.options.saved!;
    return (
      <View testID="add-saved" style={{ gap: 10 }}>
        <Quote words={asked.source.words} />
        <Text style={{ fontSize: 16, color: p.ink }}>
          {copy.savedBefore}
          {saved.name}
          {saved.field ? fill(copy.savedField, { field: saved.field }) : '.'}
        </Text>
        <Btn wide label={copy.openRoot} onPress={() => ctl.openRoot(saved.rootId)} testID="add-open-saved" />
        <Btn wide variant="quiet" label={copy.another} onPress={ctl.back} testID="add-another" />
      </View>
    );
  }
  if (step.name === 'keep') return <Keep key={step.root.id} {...props} asked={{ ...asked, step }} />;
  if (step.name === 'new') return <NewRoot {...props} typed={step.typed} />;
  return (
    <View>
      <Quote words={asked.source.words} />
      <Choose {...props} />
    </View>
  );
}

/** «Añadido a Vera», with the way to it and the way back. */
function Toast({ ctl }: { ctl: AdditionController }) {
  const p = usePalette();
  const toast = ctl.toast!;
  const action = (label: string, onPress: () => void, testID: string) => (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 8 }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.window }}>{label}</Text>
    </Pressable>
  );
  return (
    <View testID="add-toast" accessibilityLiveRegion="polite" style={{ flexDirection: 'row', alignItems: 'center', gap: 4, marginHorizontal: 16, marginVertical: 8, paddingLeft: 14, paddingRight: 6, minHeight: 48, borderRadius: 14, backgroundColor: p.ink, alignSelf: 'center', width: '92%', maxWidth: 480 }}>
      <Text style={{ flex: 1, fontSize: 15, color: p.window }}>{toast.text}</Text>
      {toast.added ? action(copy.open, () => ctl.openRoot(toast.added!.rootId), 'add-toast-open') : null}
      {toast.added ? action(copy.undo, ctl.undo, 'add-toast-undo') : null}
      <IconButton name="x" label={copy.close} color={p.window} onPress={ctl.dismiss} testID="add-toast-close" />
    </View>
  );
}

export function Addition({ ctl, catalogue, wide, gender }: { ctl: AdditionController; catalogue: RootCatalogue | null; wide: boolean; gender: Gender }) {
  const p = usePalette();
  const { asked } = ctl;
  if (!asked) return null;
  const types = catalogue?.types ?? [];
  const { step } = asked;
  const title = step.name === 'keep' ? step.root.name : step.name === 'new' ? copy.newTitle : copy.title;
  const back = step.name === 'keep' || step.name === 'new' ? { label: copy.back, onPress: ctl.back } : undefined;
  const body = <AdditionBody ctl={ctl} asked={asked} types={types} gender={gender} />;
  if (!wide) {
    return (
      <PhoneSheet visible onClose={ctl.close} top={step.name === 'choose' ? 110 : 250} title={title} back={back} testID="panel-add">
        {body}
      </PhoneSheet>
    );
  }
  return (
    <AppModal visible transparent animationType="fade" onRequestClose={ctl.close}>
      <View style={{ flex: 1, alignItems: 'center', justifyContent: 'center', padding: 24 }}>
        <Pressable accessibilityLabel={words.close} onPress={ctl.close} style={{ position: 'absolute', top: 0, left: 0, right: 0, bottom: 0, backgroundColor: withAlpha(p.scrimRgb, 0.12) }} />
        <View testID="panel-add" accessibilityViewIsModal style={{ width: 380, maxHeight: '85%', borderRadius: 14, backgroundColor: p.window, boxShadow: `0 8px 30px ${withAlpha(p.shadowRgb, 0.22)}` }}>
          <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 50, paddingHorizontal: 8 }}>
            {back ? <IconButton name="chevron-left" label={back.label} onPress={back.onPress} testID="sheet-back" /> : null}
            <Text accessibilityRole="header" numberOfLines={1} style={{ flex: 1, paddingLeft: 6, fontSize: 17, fontWeight: '600', color: p.ink }}>{title}</Text>
            <IconButton name="x" label={copy.close} onPress={ctl.close} testID="sheet-close" />
          </View>
          <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ padding: 16, paddingTop: 0 }}>
            {body}
          </ScrollView>
        </View>
      </View>
    </AppModal>
  );
}

/**
 * Over the tools: what was just added, or «Añadir a una raíz» while words are selected. The board puts the second in the system's
 * own menu, which an app cannot add to without taking «Cortar» and «Pegar» out of it.
 */
export function AdditionLine({ ctl, selected, onAdd }: { ctl: AdditionController; selected: boolean; onAdd: () => void }) {
  const p = usePalette();
  if (ctl.toast) return <Toast ctl={ctl} />;
  if (!selected) return null;
  return (
    <Pressable testID="add-to-root" accessibilityRole="button" accessibilityLabel={copy.title} onPress={onAdd} style={{ alignSelf: 'center', marginVertical: 6, minHeight: 44, justifyContent: 'center', paddingHorizontal: 18, borderRadius: 22, backgroundColor: p.ink }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.window }}>{copy.title}</Text>
    </Pressable>
  );
}
