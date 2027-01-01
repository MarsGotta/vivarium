// What one moment or one secret says, in the iPhone's sheet or the iPad's column: where it can go, what the person believes until
// then, what is already let drop and what happens if it is known; or its history, and in a guide where it is named and explained.
import { useState, type ReactNode } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import type { Discoveries, DiscoverySecret, Stands } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { fill } from '@ui/copy/es';
import { READER, nameOf, partLabel } from '@ui/rules/story/discoveries';
import { placedSaid, type Selection } from '@ui/rules/story/discoveries-act';
import { type Choice, choices, heading, planned, soFar, toCome } from '@ui/rules/story/discoveries-panel';

import { discovered } from '../../../copy/copy';
import type { Save, Written } from './use-discoveries';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, Card, Sec, prose } from '../../../ui/kit';
import { Link } from './bits';
import { Guide, GuideActions } from './guide';

export interface PanelProps {
  readonly read: Discoveries;
  readonly selection: Exclude<Selection, null | { kind: 'add' }>;
  readonly summaries: ReadonlyMap<string, string>;
  readonly written: Written | null;
  readonly onSave: (save: Save) => void;
  readonly onSelect: (selection: Selection) => void;
  readonly onPart: (at: number) => void;
  readonly onWrite: (part: string) => void;
  readonly onUnwritten: () => void;
  readonly onFine: (key: string, fact: string) => void;
  readonly onRoot: (id: string) => void;
  readonly onAsk: (secret: DiscoverySecret) => void;
}

export function secretOf(read: Discoveries, id: string): DiscoverySecret | null {
  return read.secrets.find((one) => one.id === id) ?? null;
}

/** The person's moment being placed, when the panel is on one that waits. */
function momentOf(read: Discoveries, selection: PanelProps['selection'], secret: DiscoverySecret) {
  if (selection.kind !== 'moment') return null;
  const claim = planned(secret, selection.who);
  if (!claim?.planned) return null;
  return { who: selection.who, know: claim.planned.know, at: claim.planned.at, believes: claim.believes ?? '', back: selection.fromHistory };
}

type Moment = NonNullable<ReturnType<typeof momentOf>>;

/** A part, or what happens in one of them, on a line of its own. */
function Item({ lead, onLead, children, testID }: { lead: string; onLead?: () => void; children: ReactNode; testID?: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 12, paddingVertical: 6 }}>
      <View style={{ minWidth: 62 }}>
        {onLead ? <Link label={lead} onPress={onLead} /> : <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{lead}</Text>}
      </View>
      {/* Level with the number: a link is 44 points tall with its words in the middle. */}
      <View style={{ flex: 1, paddingTop: onLead ? 12 : 0 }}>{children}</View>
    </View>
  );
}

/** The question, in bold; who finds it out has a line of its own only when more than one person waits. Both open what can be done. */
function Turn({ props, secret, at, says }: { props: PanelProps; secret: DiscoverySecret; at: Moment; says: string }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  const name = nameOf(props.read, at.who);
  const turn = (to: Stands) => {
    setOpen(false);
    if (to === at.know) return;
    props.onSave({ secret: secret.id, change: { kind: 'stage', who: at.who, from: at.know, to }, said: fill(to === 'knows' ? copy.stageLearns : copy.stageSuspects, { name }) });
  };
  const remove = () => {
    setOpen(false);
    props.onSave({ secret: secret.id, change: { kind: 'remove', who: at.who }, said: fill(copy.removed, { name, secret: secret.name }) });
  };
  const item = (label: string, onPress: () => void, testID: string, on?: boolean) => (
    <Pressable testID={testID} accessibilityRole="menuitem" accessibilityState={{ checked: on }} accessibilityLabel={label} onPress={onPress} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 14 }}>
      <Text style={{ flex: 1, fontSize: 16, color: p.ink }}>{label}</Text>
      {on ? <Icon name="check" size={16} color={p.moss} /> : null}
    </Pressable>
  );
  const several = secret.claims.filter((claim) => claim.planned !== null).length > 1;
  const ask = askOf(props.read, secret, at);
  const toggle = (words: string, question: boolean) => (
    <Pressable testID="turn" accessibilityRole="button" accessibilityState={{ expanded: open }} accessibilityLabel={`${copy.turn}: ${says}`} onPress={() => setOpen(!open)} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 4 }}>
      <Text accessibilityRole={question ? 'header' : undefined} style={{ flexShrink: 1, fontSize: 16, fontWeight: question ? '700' : '600', color: p.ink }}>{words}</Text>
      <Icon name={open ? 'chevron-up' : 'chevron-down'} size={16} color={p.ink2} />
    </Pressable>
  );
  return (
    <View>
      {several ? toggle(says, false) : toggle(ask, true)}
      {open ? (
        <View testID="turns" style={{ borderRadius: 12, backgroundColor: p.raised, paddingVertical: 2 }}>
          {item(copy.turnSuspects, () => turn('suspects'), 'turn-suspects', at.know === 'suspects')}
          {item(copy.turnLearns, () => turn('knows'), 'turn-knows', at.know === 'knows')}
          {item(fill(copy.remove, { name }), remove, 'turn-remove')}
        </View>
      ) : null}
      {several ? <Text accessibilityRole="header" style={{ marginTop: 8, fontSize: 16, fontWeight: '700', color: p.ink }}>{ask}</Text> : null}
    </View>
  );
}

/** «¿Dónde se entera Lena?»; who reads is asked as the Mac asks it. */
function askOf(read: Discoveries, secret: DiscoverySecret, at: Moment): string {
  if (at.who === READER) return heading(read, secret, at.who, at.know).ask;
  return fill(at.know === 'suspects' ? discovered.askSuspects : discovered.askLearns, { name: nameOf(read, at.who) });
}

function ChoiceRow({ label, text, on, onPress, testID }: { label: string; text: string; on: boolean; onPress: () => void; testID: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="radio" accessibilityState={{ checked: on }} accessibilityLabel={[label, text].join(', ')} onPress={onPress} style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 12, paddingHorizontal: 14, paddingVertical: 8, borderBottomWidth: 1, borderBottomColor: p.line }}>
      <Text style={{ minWidth: 52, fontSize: 14, fontWeight: '600', color: p.ink }}>{label}</Text>
      <Text style={{ flex: 1, fontSize: 14, lineHeight: 19, color: p.ink2 }}>{text}</Text>
      {on ? <Icon name="check" size={16} color={p.moss} /> : null}
    </Pressable>
  );
}

/** Where the moment can go, what the person thinks until then and what is already let drop. */
function Choosing({ props, secret, at }: { props: PanelProps; secret: DiscoverySecret; at: Moment }) {
  const p = usePalette();
  const [all, setAll] = useState(false);
  const [words, setWords] = useState(at.believes);
  const found = choices(props.read, { secret, who: at.who, all }, props.summaries);
  const name = nameOf(props.read, at.who);
  const place = (choice: Choice | null) => {
    const said = choice ? placedSaid(at.who, at.know, name, choice.label) : copy.undecidedToast;
    props.onSave({ secret: secret.id, change: { kind: 'place', who: at.who, know: at.know, part: choice?.id ?? null }, said });
  };
  const believe = () => {
    if (words.trim() !== at.believes) props.onSave({ secret: secret.id, change: { kind: 'believes', who: at.who, words: words.trim() }, said: '' });
  };
  return (
    <View>
      <View testID="choices" accessibilityRole="radiogroup" style={{ marginTop: 8, borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden' }}>
        {found.choices.map((choice) => (
          <ChoiceRow key={choice.id} testID={`choice-${choice.label}`} label={choice.label} text={choice.text} on={choice.on} onPress={() => place(choice)} />
        ))}
        {at.at !== null ? <ChoiceRow testID="choice-none" label="—" text={copy.dontKnow} on={false} onPress={() => place(null)} /> : null}
        {found.more ? (
          <View style={{ paddingHorizontal: 14 }}>
            <Link label={copy.moreParts} onPress={() => setAll(true)} testID="more-parts" />
          </View>
        ) : null}
      </View>
      {at.who === READER ? null : (
        <>
          <Sec>{fill(copy.until, { name })}</Sec>
          <TextInput
            testID="believes"
            accessibilityLabel={fill(copy.until, { name })}
            placeholder={copy.untilEmpty}
            placeholderTextColor={p.ink3}
            value={words}
            onChangeText={setWords}
            onEndEditing={believe}
            multiline
            submitBehavior="blurAndSubmit"
            style={{ minHeight: 66, paddingHorizontal: 14, paddingVertical: 10, borderRadius: 12, backgroundColor: p.raised, fontSize: 16, color: p.ink }}
          />
        </>
      )}
      {secret.clues.length ? (
        <>
          <Sec>{copy.clues}</Sec>
          <Card style={{ paddingVertical: 2 }}>
            {secret.clues.map((clue, index) => (
              <Item key={index} lead={clue.part === null ? '' : partLabel(props.read, clue.part)} onLead={clue.part === null ? undefined : () => props.onPart(clue.part!)}>
                <Text style={{ paddingTop: clue.part === null ? 0 : 12, fontSize: 14, lineHeight: 20, color: p.ink }}>{clue.text}</Text>
              </Item>
            ))}
          </Card>
        </>
      ) : null}
    </View>
  );
}

/** What has happened with a secret, each with its sentence, and what is left to decide. */
function History({ props, secret }: { props: PanelProps; secret: DiscoverySecret }) {
  const p = usePalette();
  const past = soFar(props.read, secret);
  const coming = toCome(props.read, secret);
  return (
    <View testID="history">
      {past.length ? <Sec>{copy.soFar}</Sec> : null}
      {past.map((one) => (
        <Item key={`${one.part}-${one.know}`} lead={one.part} onLead={one.at === null ? undefined : () => props.onPart(one.at!)}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{`${one.says}${one.draft ? ` · ${copy.draft}` : ''}`}</Text>
          {one.sentence ? <Text style={[prose(false), { fontSize: 15, lineHeight: 21, color: p.ink2 }]}>{one.sentence}</Text> : null}
          {!one.sentence && one.at !== null ? <Link label={copy.noSentence} onPress={() => props.onPart(one.at!)} /> : null}
        </Item>
      ))}
      {coming.length ? <Sec>{props.read.readerOnly ? copy.open : copy.coming}</Sec> : null}
      {coming.map((one) => (
        <Item key={one.who} lead={one.part}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{one.says}</Text>
          <Link testID={`choose-${one.who}`} label={one.action} onPress={() => props.onSelect({ kind: 'moment', secret: secret.id, who: one.who, fromHistory: true })} />
        </Item>
      ))}
    </View>
  );
}

function earlyOf(read: Discoveries, secret: DiscoverySecret) {
  return read.looks.find((look) => look.kind === 'namedFirst' && read.secrets[look.secret] === secret) ?? null;
}

function Unpointed({ props, part }: { props: PanelProps; part: string }) {
  const p = usePalette();
  return (
    <View testID="written" style={{ marginTop: 8, padding: 14, borderRadius: 12, backgroundColor: p.mossWash }}>
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{copy.written}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 8 }}>
        <Btn small variant="secondary" label={copy.pointAt} onPress={() => props.onWrite(part)} testID="point-at" style={{ minHeight: 44 }} />
        <Btn small variant="quiet" label={copy.notNow} onPress={props.onUnwritten} testID="not-now" style={{ minHeight: 44 }} />
      </View>
    </View>
  );
}

function Actions({ props, secret }: { props: PanelProps; secret: DiscoverySecret }) {
  return (
    <View style={{ marginTop: 18, gap: 4 }}>
      <Btn wide variant="quiet" label={copy.openRoot} onPress={() => props.onRoot(secret.id)} testID="open-root" />
      {props.read.readerOnly ? null : <Btn wide variant="quiet" label={copy.askAi} onPress={() => props.onAsk(secret)} testID="ask-ai" />}
    </View>
  );
}

/** The panel's body; its title is the secret's name, which the sheet or the column shows. */
export function Panel(props: PanelProps) {
  const p = usePalette();
  const { read, selection, written } = props;
  const secret = secretOf(read, selection.secret);
  if (!secret) return null;
  const at = momentOf(read, selection, secret);
  const guide = read.readerOnly && secret.trail.length > 0 && !at;
  const early = guide ? earlyOf(read, secret) : null;
  return (
    <View testID="discovery-panel">
      {at?.back ? <Link label={copy.back} onPress={() => props.onSelect({ kind: 'history', secret: secret.id })} testID="back-history" /> : null}
      {at ? <Turn key={`turn-${secret.id}-${at.who}`} props={props} secret={secret} at={at} says={heading(read, secret, at.who, at.know).says} /> : null}
      {!at && secret.line ? <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{secret.line}</Text> : null}
      {written?.secret === secret.id ? <Unpointed props={props} part={written.part} /> : null}
      {guide ? <Guide read={read} secret={secret} early={early} onPart={props.onPart} /> : at ? <Choosing key={`choosing-${secret.id}-${at.who}`} props={props} secret={secret} at={at} /> : <History props={props} secret={secret} />}
      {secret.consequence ? (
        <>
          <Sec>{copy.consequence}</Sec>
          <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{secret.consequence}</Text>
        </>
      ) : null}
      {guide ? <GuideActions early={early} onFine={props.onFine} onRoot={() => props.onRoot(secret.id)} /> : <Actions props={props} secret={secret} />}
    </View>
  );
}
