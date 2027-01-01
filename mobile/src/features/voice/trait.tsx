// A trait of her voice (`iPhoneVozRasgo`, `iPadVozRasgo`): its name, how it is, when not, what it sounds like and whether she keeps it
// or wants to change it. Everything is saved as she leaves it.
import { useState } from 'react';
import { Alert, Pressable, Text, TextInput, View } from 'react-native';
import type { BlockEdit, TraitAt, VoiceAction, VoiceExample, VoiceKindView, VoiceSentence, VoiceTrait, VoiceVersion } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { fieldOutcome, matched, voiceDay } from '@ui/rules/voice/voice';

import { useSpace } from '../../space/space-context';
import type { Voices } from './use-voice';
import { exampleMeta, traitName } from './voice-model';
import { usePalette, type Palette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Group, IconButton, Row, prose } from '../../ui/kit';
import { Sheet } from '../documents/outline/sheet';
import { VoiceField } from './field';

const copy = es.voice;

/** `.vm-lab` over a card. */
export function Label({ children, aside }: { children: string; aside?: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" style={{ marginHorizontal: 4, marginTop: 16, marginBottom: 6, fontSize: 11, fontWeight: '600', letterSpacing: 0.5, textTransform: 'uppercase', color: p.ink3 }}>
      {children}
      {aside ? <Text style={{ fontWeight: '400', textTransform: 'none', letterSpacing: 0 }}>{` · ${aside}`}</Text> : null}
    </Text>
  );
}

export const card = (p: Palette) => ({ padding: 14, borderRadius: 12, backgroundColor: p.raised }) as const;

export interface TraitTarget {
  readonly kind: string;
  /** The trait's place in its kind, or null for one not in the list yet. */
  readonly index: number | null;
}

export interface TraitEditorProps {
  readonly voices: Voices;
  readonly kind: VoiceKindView;
  readonly target: TraitTarget;
  readonly year: number;
  /** The trait joined the list, moved or left it. */
  readonly onTarget: (target: TraitTarget | null) => void;
  readonly onSentence: (example: VoiceExample) => void;
  readonly sentences: (query: string) => readonly VoiceSentence[];
}

type OnTrait = (make: (at: TraitAt) => VoiceAction) => ReturnType<Voices['change']>;

function useTrait({ voices, target }: TraitEditorProps): OnTrait {
  return (make) =>
    voices.change(target.kind, (now) => {
      const item = target.index === null ? undefined : now.items[target.index];
      return item && target.index !== null ? make({ index: target.index, stamp: item.stamp }) : null;
    });
}

function Example({ example, year, onRemove, onReplace, onKeep, onSentence }: { example: VoiceExample; year: number; onRemove: () => void; onReplace: (text: string) => void; onKeep: () => void; onSentence: () => void }) {
  const p = usePalette();
  const moved = example.at?.moved;
  return (
    <View style={{ marginBottom: 8, padding: 12, borderRadius: 12, backgroundColor: p.mossWash }}>
      <View style={{ flexDirection: 'row', alignItems: 'flex-start' }}>
        <Text style={[prose(false), { flex: 1, fontSize: 15, lineHeight: 22, color: p.ink }]}>{example.text}</Text>
        <IconButton name="x" label={copy.removePassage} color={p.ink3} onPress={onRemove} testID="example-remove" />
      </View>
      {example.at && !moved ? (
        <Pressable accessibilityRole="button" accessibilityLabel={`${copy.goToSentence}: ${exampleMeta(example, year)}`} onPress={onSentence} testID="example-go" hitSlop={10}>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{exampleMeta(example, year)}</Text>
        </Pressable>
      ) : (
        <Text style={{ fontSize: 13, color: p.ink3 }}>{exampleMeta(example, year)}</Text>
      )}
      {moved ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 8 }}>
          {moved.sentence ? <Btn small variant="secondary" label={copy.useNew} onPress={() => onReplace(moved.sentence as string)} testID="example-use-new" /> : null}
          <Btn small variant="quiet" label={copy.keepOld} onPress={onKeep} testID="example-keep" />
        </View>
      ) : null}
    </View>
  );
}

function Found({ sentence, query, onPick }: { sentence: VoiceSentence; query: string; onPick: () => void }) {
  const p = usePalette();
  const parts = matched(sentence.text, query);
  return (
    <Pressable accessibilityRole="button" onPress={onPick} testID="passage-found" style={{ minHeight: 44, paddingVertical: 8, borderBottomWidth: 1, borderBottomColor: p.line }}>
      <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink }]}>
        {parts.before}
        <Text style={{ fontWeight: '700' }}>{parts.match}</Text>
        {parts.after}
      </Text>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{sentence.label}</Text>
    </Pressable>
  );
}

/** «Añadir un pasaje»: found in her parts and saved with its link, or pasted. */
function PassageSheet({ sentences, onAdd, onClose }: { sentences: TraitEditorProps['sentences']; onAdd: (text: string, workId: string | null, branchId: string | null) => void; onClose: () => void }) {
  const p = usePalette();
  const [query, setQuery] = useState('');
  const [pasted, setPasted] = useState('');
  const input = { minHeight: 44, paddingHorizontal: 12, paddingVertical: 10, borderRadius: 10, backgroundColor: p.raised, color: p.ink, fontSize: 16 } as const;
  const found = query.trim() ? sentences(query) : [];
  return (
    <Sheet title={copy.addPassage} testID="passage-sheet" onClose={onClose}>
      <Label>{copy.findPassage}</Label>
      <TextInput testID="passage-search" accessibilityLabel={copy.searchLabel} placeholder={copy.searchLabel} placeholderTextColor={p.ink3} value={query} onChangeText={setQuery} style={input} />
      {found.map((sentence, at) => (
        <Found key={at} sentence={sentence} query={query} onPick={() => onAdd(sentence.text, sentence.workId, sentence.branchId)} />
      ))}
      <Label>{copy.pastePassage}</Label>
      <TextInput testID="passage-paste" accessibilityLabel={copy.pastedLabel} value={pasted} onChangeText={setPasted} multiline style={[input, { minHeight: 88, textAlignVertical: 'top' }]} />
      <View style={{ marginTop: 10 }}>
        <Btn wide variant="secondary" label={copy.pasteAdd} disabled={!pasted.trim()} onPress={() => onAdd(pasted, null, null)} testID="passage-add" />
      </View>
    </Sheet>
  );
}

/** «Ver cambios»: how the trait was said before, to go back to. */
function HistorySheet({ versions, year, onBack, onClose }: { versions: readonly VoiceVersion[]; year: number; onBack: (id: string) => void; onClose: () => void }) {
  return (
    <Sheet title={copy.history} testID="history-sheet" onClose={onClose}>
      <Group>
        {versions.map((version) => (
          <Row
            key={version.id}
            title={version.name}
            meta={version.current ? copy.now : voiceDay(version.date, year)}
            detail={version.current ? undefined : copy.backTo}
            onPress={version.current ? undefined : () => onBack(version.id)}
            testID={`version-${version.id}`}
          />
        ))}
      </Group>
    </Sheet>
  );
}

export function TraitMenu({ item, count, index, actions, onClose }: { item: VoiceTrait; count: number; index: number; actions: { move: (to: number) => void; duplicate: () => void; history: () => void; remove: () => void }; onClose: () => void }) {
  const then = (run: () => void) => () => {
    onClose();
    run();
  };
  const confirm = () =>
    Alert.alert(fill(copy.removeHeading, { name: traitName(item) }), copy.removeBody, [
      { text: copy.cancel, style: 'cancel' },
      { text: copy.remove, style: 'destructive', onPress: then(actions.remove) },
    ]);
  return (
    <Sheet title={traitName(item)} testID="trait-menu" onClose={onClose}>
      <Group>
        {index > 0 ? <Row title={es.outlineViews.moveBefore} onPress={then(() => actions.move(index - 1))} testID="trait-before" /> : null}
        {index < count - 1 ? <Row title={es.outlineViews.moveAfter} onPress={then(() => actions.move(index + 1))} testID="trait-after" /> : null}
        <Row title={copy.duplicate} onPress={then(actions.duplicate)} testID="trait-duplicate" />
        <Row title={copy.history} onPress={then(actions.history)} testID="trait-history" />
        <Row title={copy.remove} warn onPress={confirm} testID="trait-remove" />
      </Group>
    </Sheet>
  );
}

function Name({ item, onName }: { item: VoiceTrait | null; onName: (name: string) => boolean }) {
  const p = usePalette();
  const [draft, setDraft] = useState(item?.name ?? '');
  const commit = () => {
    const name = draft.trim();
    if (!name) setDraft(item?.name ?? '');
    else if (name !== item?.name && !onName(name)) setDraft(item?.name ?? '');
  };
  return (
    <TextInput
      testID="trait-name"
      accessibilityLabel={copy.nameLabel}
      placeholder={copy.namePlaceholder}
      placeholderTextColor={p.ink3}
      value={draft}
      onChangeText={setDraft}
      onBlur={commit}
      onSubmitEditing={commit}
      autoFocus={!item}
      multiline
      submitBehavior="blurAndSubmit"
      style={[prose(true, 26), { marginHorizontal: 4, fontSize: 26, lineHeight: 32, color: p.ink, padding: 0 }]}
    />
  );
}

/** How it is and when not. For a trait without a name yet they are kept until it joins the list with them. */
function Fields({ props, item }: { props: TraitEditorProps; item: VoiceTrait | null }) {
  const p = usePalette();
  const onTrait = useTrait(props);
  const save = (whenNot: boolean) => (edits: BlockEdit[], was: string) => {
    const view = onTrait((at) => ({ type: 'writeTrait', at, whenNot, was, edits }));
    const kind = view ? view.kinds.find((one) => one.id === props.target.kind) : props.voices.now(props.target.kind);
    const now = props.target.index === null ? undefined : kind?.items[props.target.index];
    return fieldOutcome(view !== null, now ? (whenNot ? { blocks: now.whenBlocks, was: now.whenNot } : { blocks: now.howBlocks, was: now.how }) : null, was);
  };
  const key = `${props.target.kind}/${props.target.index}`;
  // By its name, which stays with it when the list is put in another order.
  const held = `${props.target.kind}/${item?.name ?? ''}`;
  return (
    <>
      <Label>{copy.how}</Label>
      <View style={card(p)}>
        <VoiceField key={`${key}/how`} field={`${held}/how`} testID="trait-how" label={copy.how} placeholder={copy.howPlaceholder} blocks={item?.howBlocks ?? []} markdown={item?.how ?? ''} save={save(false)} />
      </View>
      <Label aside={copy.optional}>{copy.whenNot}</Label>
      <View style={card(p)}>
        <VoiceField key={`${key}/when`} field={`${held}/when`} testID="trait-when" label={copy.whenNot} blocks={item?.whenBlocks ?? []} markdown={item?.whenNot ?? ''} quiet save={save(true)} />
      </View>
    </>
  );
}

function Sounds({ props, item, onAdd }: { props: TraitEditorProps; item: VoiceTrait; onAdd: () => void }) {
  const p = usePalette();
  const onTrait = useTrait(props);
  return (
    <>
      <Label aside={copy.soundsHint}>{copy.sounds}</Label>
      {item.examples.map((example, at) => (
        <Example
          key={`${at}-${example.text}`}
          example={example}
          year={props.year}
          onRemove={() => onTrait((trait) => ({ type: 'removeExample', at: trait, example: at }))}
          onReplace={(text) => onTrait((trait) => ({ type: 'replaceExample', at: trait, example: at, text }))}
          onKeep={() => props.voices.change(props.target.kind, () => ({ type: 'keepPassage', text: example.text }))}
          onSentence={() => props.onSentence(example)}
        />
      ))}
      <Pressable accessibilityRole="button" onPress={onAdd} testID="trait-add-passage" style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, paddingHorizontal: 4 }}>
        <Icon name="plus" size={16} color={p.moss} />
        <Text style={{ fontSize: 16, color: p.moss }}>{copy.addPassage}</Text>
      </Pressable>
    </>
  );
}

function Keeping({ item, onMark }: { item: VoiceTrait; onMark: (change: boolean) => void }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 18, gap: 6 }}>
      <View accessibilityRole="radiogroup" accessibilityLabel={copy.keepQuestion} style={{ flexDirection: 'row', padding: 2, borderRadius: 10, backgroundColor: p.sunk }}>
        {[false, true].map((change) => (
          <Pressable
            key={String(change)}
            testID={change ? 'trait-change' : 'trait-keep'}
            accessibilityRole="radio"
            accessibilityState={{ checked: item.change === change }}
            onPress={() => item.change !== change && onMark(change)}
            style={{ flex: 1, minHeight: 44, borderRadius: 8, alignItems: 'center', justifyContent: 'center', backgroundColor: item.change === change ? p.raised : 'transparent' }}
          >
            <Text style={{ fontSize: 14, fontWeight: item.change === change ? '600' : '500', color: p.ink }}>{change ? copy.change : copy.keep}</Text>
          </Pressable>
        ))}
      </View>
      <Text style={{ textAlign: 'center', fontSize: 13, color: p.ink3 }}>{copy.changeHint}</Text>
    </View>
  );
}

/** The trait's page. `menu` asks for «Más», which the bar holds on the iPhone and the column on the iPad. */
export function TraitEditor(props: TraitEditorProps & { menu: boolean; onMenuClose: () => void }) {
  const { voices, kind, target, onTarget } = props;
  const item = target.index === null ? null : (kind.items[target.index] ?? null);
  const onTrait = useTrait(props);
  const [adding, setAdding] = useState(false);
  const [versions, setVersions] = useState<readonly VoiceVersion[] | null>(null);
  const { space } = useSpace();
  const rename = (name: string): boolean => {
    if (item) return onTrait((at) => ({ type: 'nameTrait', at, name })) !== null;
    const view = voices.change(target.kind, () => ({ type: 'addTrait', name, how: [], whenNot: [] }));
    const items = view?.kinds.find((one) => one.id === target.kind)?.items.length ?? 0;
    if (items > 0) onTarget({ kind: target.kind, index: items - 1 });
    return items > 0;
  };
  const history = () => {
    if (item && space) setVersions(JSON.parse(space.voiceHistory(target.kind, item.name)) as VoiceVersion[]);
  };
  return (
    <View key={`${target.kind}/${target.index}`} testID="voice-trait">
      <Name item={item} onName={rename} />
      {item ? <Fields props={props} item={item} /> : null}
      {item ? <Sounds props={props} item={item} onAdd={() => setAdding(true)} /> : null}
      {item ? <Keeping item={item} onMark={(change) => onTrait((at) => ({ type: 'markTrait', at, change }))} /> : null}
      {adding ? (
        <PassageSheet
          sentences={props.sentences}
          onAdd={(text, workId, branchId) => {
            // What could not be kept stays in its sheet, with the words pasted there.
            if (onTrait((at) => ({ type: 'addExample', at, example: { text, workId, branchId } }))) setAdding(false);
          }}
          onClose={() => setAdding(false)}
        />
      ) : null}
      {props.menu && item && target.index !== null ? (
        <TraitMenu
          item={item}
          index={target.index}
          count={kind.items.length}
          onClose={props.onMenuClose}
          actions={{
            move: (to) => onTrait((at) => ({ type: 'moveTrait', at, to })) && onTarget({ kind: target.kind, index: to }),
            duplicate: () => onTrait((at) => ({ type: 'duplicateTrait', at })) && onTarget({ kind: target.kind, index: (target.index ?? 0) + 1 }),
            history,
            remove: () => onTrait((at) => ({ type: 'removeTrait', at })) && onTarget(null),
          }}
        />
      ) : null}
      {versions ? (
        <HistorySheet
          versions={versions}
          year={props.year}
          onBack={(id) => {
            voices.change(target.kind, () => ({ type: 'restore', id }));
            setVersions(null);
          }}
          onClose={() => setVersions(null)}
        />
      ) : null}
    </View>
  );
}
