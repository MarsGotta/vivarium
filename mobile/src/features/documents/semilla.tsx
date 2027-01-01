// P19 Semilla: the work in one sentence and the question it asks, the people it follows and what she decided. «Decidir» and «Descartar»
// on a proposal are the two edits the desktop's view makes to one paragraph; «Añadir» and the paragraph edited in place wait for the Mac.
import { Pressable, Text, View } from 'react-native';

import { treePages } from '../../copy/copy';
import { type DecisionCard, type PersonCard, type ZeedModel } from './docs';
import { usePalette, withAlpha } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Group, Row, Sec, prose, proseItalic } from '../../ui/kit';
import { Decided, DocHead, Ini, Mention, Notes, Wrap, toneOf, useWide } from './chrome';
import { es } from '@ui/copy/es';

export interface SemillaProps {
  readonly model: ZeedModel;
  readonly onDecide: (blockId: string) => void;
  readonly onDiscard: (blockId: string) => void;
  readonly onOpen: (kind: 'outline' | 'tone') => void;
}

function Premise({ model, size, line }: { model: ZeedModel; size: number; line: number }) {
  const p = usePalette();
  return (
    <Text style={[prose(false), { fontSize: size, lineHeight: line, color: p.inkSoft }]}>
      {model.premise.map((segment, at) => (segment.root ? <Mention key={at}>{segment.text}</Mention> : segment.text))}
    </Text>
  );
}

function Person({ person, wide }: { person: PersonCard; wide: boolean }) {
  const p = usePalette();
  const t = toneOf(p, person.tone);
  return (
    <View
      testID={`person-${person.blockId}`}
      style={{ flex: 1, flexDirection: 'row', gap: wide ? 14 : 12, paddingVertical: wide ? 16 : 12, paddingHorizontal: wide ? 18 : 14, borderRadius: 12, backgroundColor: p.raised, borderTopWidth: 3, borderTopColor: t.ink, boxShadow: `0 0 0 1px ${p.line}` }}
    >
      <Ini text={person.initials} tone={person.tone} size={44} />
      <View style={{ flex: 1, minWidth: 0 }}>
        <Text style={{ fontSize: wide ? 15 : 15, fontWeight: '600', color: p.ink }}>
          {person.name}
          {person.role ? <Text style={{ fontSize: wide ? 12 : 13, fontWeight: '400', color: p.ink3 }}>{`  ${person.role}`}</Text> : null}
        </Text>
        {wide ? (
          <View style={{ marginTop: 8, gap: 4 }}>
            {[person.wants, person.fears].map((saying) =>
              saying ? (
                <View key={saying.label} style={{ flexDirection: 'row', gap: 10 }}>
                  <Text style={{ width: 64, fontSize: 13, lineHeight: 19, color: p.ink3 }}>{saying.label}</Text>
                  <Text style={{ flex: 1, fontSize: 13, lineHeight: 19, color: p.ink }}>{saying.text}</Text>
                </View>
              ) : null,
            )}
          </View>
        ) : (
          <Text style={{ marginTop: 3, fontSize: 14, lineHeight: 19, color: p.ink2 }}>{person.line}</Text>
        )}
      </View>
    </View>
  );
}

function ProposalActions({ blockId, onDecide, onDiscard }: { blockId: string; onDecide: (id: string) => void; onDiscard: (id: string) => void }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 16, marginLeft: 'auto' }}>
      <Pressable accessibilityRole="button" onPress={() => onDiscard(blockId)} testID={`discard-${blockId}`} hitSlop={10}>
        <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{es.docViews.discard}</Text>
      </Pressable>
      <Pressable accessibilityRole="button" onPress={() => onDecide(blockId)} testID={`decide-${blockId}`} hitSlop={10}>
        <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{es.docViews.decide}</Text>
      </Pressable>
    </View>
  );
}

function DecisionTile({ card, onDecide, onDiscard }: { card: DecisionCard; onDecide: (id: string) => void; onDiscard: (id: string) => void }) {
  const p = usePalette();
  const kept = card.kind === 'keptForEnd';
  const proposed = card.kind === 'proposed';
  return (
    <View
      testID={`decision-${card.key}`}
      style={{
        flexBasis: '31%',
        flexGrow: 1,
        minWidth: 220,
        gap: 6,
        padding: 14,
        paddingHorizontal: 16,
        borderRadius: 12,
        backgroundColor: kept ? p.leaf : proposed ? 'transparent' : p.raised,
        borderWidth: proposed ? 1.5 : 1,
        borderStyle: proposed ? 'dashed' : 'solid',
        borderColor: proposed ? p.line2 : p.line,
      }}
    >
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        {kept ? <Icon name="lock" size={14} color={p.ink} /> : null}
        <Text style={{ fontSize: 14, lineHeight: 19, fontWeight: '600', color: p.ink }}>{card.title}</Text>
      </View>
      {card.text ? <Text style={[prose(false), { fontSize: 14, lineHeight: 21, color: kept ? p.ink : p.ink2 }]}>{card.text}</Text> : null}
      <View style={{ marginTop: 'auto', paddingTop: 6, flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 6 }}>
        {proposed ? (
          <>
            <Text style={{ fontSize: 11, color: p.ink3 }}>{es.zeedView.proposal}</Text>
            <ProposalActions blockId={card.blockId} onDecide={onDecide} onDiscard={onDiscard} />
          </>
        ) : (
          <Decided label={es.docViews.decided} day={card.foot} small />
        )}
      </View>
    </View>
  );
}

/** `.vm-row` of the iPhone's list: the decision's name, and under it its state and day. */
function DecisionRow({ card, onDecide, onDiscard }: { card: DecisionCard; onDecide: (id: string) => void; onDiscard: (id: string) => void }) {
  const p = usePalette();
  const kept = card.kind === 'keptForEnd';
  const proposed = card.kind === 'proposed';
  return (
    <View testID={`decision-${card.key}`} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12, backgroundColor: kept ? p.leaf : 'transparent' }}>
      {kept ? <Icon name="lock" size={18} color={p.ink2} /> : null}
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{card.title}</Text>
        {card.text && (kept || proposed) ? <Text style={[prose(false), { marginTop: 2, fontSize: 14, lineHeight: 20, color: p.ink2 }]}>{card.text}</Text> : null}
        <View style={{ marginTop: 2, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {kept ? (
            <Text style={{ fontSize: 13, color: p.ink2 }}>{es.docViews.keptNote.replace(/^·\s*/, '').replace(/^./, (c) => c.toLocaleUpperCase('es'))}</Text>
          ) : proposed ? (
            <>
              <Text style={{ fontSize: 13, color: p.ink3 }}>{es.zeedView.proposal}</Text>
              <ProposalActions blockId={card.blockId} onDecide={onDecide} onDiscard={onDiscard} />
            </>
          ) : (
            <Decided label={es.docViews.decided} day={card.foot} />
          )}
        </View>
      </View>
    </View>
  );
}

/** Who a work that is no narrative is for: a name and what they need, with no initials and no thread. */
function Readers({ people }: { people: readonly PersonCard[] }) {
  return (
    <Group testID="readers">
      {people.map((person) => (
        <Row key={person.blockId} title={person.name} detail={person.line} testID={`person-${person.blockId}`} />
      ))}
    </Group>
  );
}

export function Semilla({ model, onDecide, onDiscard, onOpen }: SemillaProps) {
  const p = usePalette();
  const wide = useWide();
  const hero = (
    <View testID="zeed-hero" style={{ flexDirection: wide ? 'row' : 'column', gap: wide ? 28 : 12, padding: wide ? 24 : 16, paddingHorizontal: wide ? 28 : 16, borderRadius: 14, backgroundColor: p.mossWash, boxShadow: `0 0 0 1px ${withAlpha(p.mossRgb, 0.14)}` }}>
      <View style={{ flex: 1 }}>
        {model.eyebrow ? <Text style={{ fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{model.eyebrow}</Text> : null}
        {model.title ? <Text accessibilityRole="header" style={[proseItalic(false), { marginTop: 4, fontSize: wide ? 38 : 28, lineHeight: wide ? 44 : 34, color: p.ink }]}>{model.title}</Text> : null}
        {model.premise.length ? (
          <View style={{ marginTop: wide ? 10 : 6 }}>
            <Premise model={model} size={wide ? 18 : 16} line={wide ? 28 : 24} />
          </View>
        ) : null}
      </View>
      {model.question ? (
        <View style={{ width: wide ? 300 : undefined, alignSelf: 'stretch', gap: 6, padding: wide ? 16 : 12, paddingHorizontal: wide ? 18 : 14, borderRadius: 10, backgroundColor: p.raised, boxShadow: wide ? `0 0 0 1px ${p.line}` : undefined }}>
          <Text style={{ fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.ink3 }}>{model.free ? es.freeZeed.takeaway : wide ? es.zeedView.question : treePages.question}</Text>
          <Text style={[prose(false), { fontSize: wide ? 20 : 18, lineHeight: wide ? 27 : 24, color: p.ink }]}>{model.question}</Text>
          {wide && model.answered ? <Text style={{ marginTop: 'auto', fontSize: 13, lineHeight: 18, color: p.ink3 }}>{model.answered}</Text> : null}
        </View>
      ) : null}
    </View>
  );

  const people = model.people.length ? (
    <>
      {wide ? (
        <Text style={{ marginTop: 22, marginBottom: 10, fontSize: 14, fontWeight: '600', color: p.ink }}>{model.peopleHeading}</Text>
      ) : (
        <Sec>{model.peopleHeading}</Sec>
      )}
      {model.free ? <Readers people={model.people} /> : <View style={{ flexDirection: wide ? 'row' : 'column', alignItems: 'stretch', gap: wide ? 0 : 8 }}>
        {model.people.map((person, at) => (
          <View key={person.blockId} style={{ flex: wide ? 1 : undefined, flexDirection: 'row', alignItems: 'stretch' }}>
            {wide && at === 1 && model.swap ? (
              <View style={{ width: 120, alignItems: 'center', justifyContent: 'center', gap: 6, paddingHorizontal: 8 }}>
                <View style={{ width: 32, height: 32, borderRadius: 16, backgroundColor: p.sunk, alignItems: 'center', justifyContent: 'center' }}>
                  <Icon name="arrow-left-right" size={16} color={p.ink2} />
                </View>
                <Text style={{ fontSize: 11, lineHeight: 15, textAlign: 'center', color: p.ink3 }}>{model.swap}</Text>
              </View>
            ) : wide && at === 1 ? (
              <View style={{ width: 16 }} />
            ) : null}
            <Person person={person} wide={wide} />
          </View>
        ))}
      </View>}
    </>
  ) : null;

  const decisions = model.decisions.length ? (
    <>
      {wide ? (
        <View style={{ marginTop: 22, marginBottom: 10, flexDirection: 'row', alignItems: 'baseline', gap: 10 }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{es.zeedView.decisions}</Text>
          <Text style={{ fontSize: 12, color: p.ink3 }}>{model.decisionsCount}</Text>
        </View>
      ) : (
        <Sec more={model.decisionsCount.replace(/ decididas?/, '')}>{es.zeedView.decisions}</Sec>
      )}
      {wide ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 10 }}>
          {model.decisions.map((card) => (
            <DecisionTile key={card.key} card={card} onDecide={onDecide} onDiscard={onDiscard} />
          ))}
        </View>
      ) : (
        <View testID="decisions" style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
          {model.decisions.map((card, at) => (
            <View key={card.key}>
              {at > 0 ? <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} /> : null}
              <DecisionRow card={card} onDecide={onDecide} onDiscard={onDiscard} />
            </View>
          ))}
        </View>
      )}
    </>
  ) : null;

  const links = (
    <View style={{ marginTop: 22, flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{es.zeedView.leadsTo}</Text>
      {model.links.outline ? <Chip icon="list-ordered" label={es.zeedView.outline} onPress={() => onOpen('outline')} /> : null}
      {model.links.tone ? <Chip icon="audio-lines" label={es.zeedView.tone} onPress={() => onOpen('tone')} /> : null}
      {model.links.people ? <Chip icon="user" label={model.links.people} /> : null}
      {model.links.watches ? <Text style={{ fontSize: 12, color: p.ink3, flexShrink: 1 }}>{es.zeedView.watches}</Text> : null}
    </View>
  );

  if (wide) {
    return (
      <Wrap max={1000}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          <Icon name="sprout" size={14} color={p.moss} />
          <Text style={{ fontSize: 13, color: p.ink3 }}>{es.zeedView.eyebrow}</Text>
          <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{model.updated}</Text>
        </View>
        <View style={{ marginTop: 12 }}>{hero}</View>
        {people}
        {decisions}
        {links}
        <Notes notes={model.notes} />
      </Wrap>
    );
  }
  return (
    <View testID="semilla">
      <DocHead icon="sprout">{es.zeedView.eyebrow}</DocHead>
      {hero}
      {people}
      {decisions}
      <Notes notes={model.notes} />
    </View>
  );
}

function Chip({ icon, label, onPress }: { icon: string; label: string; onPress?: () => void }) {
  const p = usePalette();
  return (
    <Pressable accessibilityRole={onPress ? 'button' : undefined} disabled={!onPress} onPress={onPress} style={{ flexDirection: 'row', alignItems: 'center', gap: 6, height: 26, paddingHorizontal: 10, borderRadius: 13, backgroundColor: p.sunk }}>
      <Icon name={icon} size={14} color={p.ink2} />
      <Text style={{ fontSize: 12, fontWeight: '500', color: p.ink2 }}>{label}</Text>
    </Pressable>
  );
}
