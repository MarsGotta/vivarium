// The pieces of «Nuevo árbol» (P3) as `vivarium-movil.css` draws them: the bubbles (`.vm-msg`), the kinds (`.vm-pick`), the name
// she gives the tree, the roots a reply proposed with their exact words, what waits for the Mac, the card that says how the tree
// would start (`.vm-card`), the pill to write in (`.vm-input`) and the sheet where the Semilla is written and the roots decided.
import { useRef, type ReactNode } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { RootDecision, Zeed, ZeedField } from '@engine/bindings';

import { queueState, type Queued } from '../../team/ai';
import { FIELDS, type FormChip, type RootCard, type ThreadTurn } from './new-tree';
import { newTreeWords as words } from '../../../copy/new-tree-copy';
import { ai as aiWords } from '../../../copy/copy';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';
import { Btn, Eyebrow } from '../../../ui/kit';
import { AppModal } from '../../../ui/modal';
import type { Work } from '../../../platform/use-wait';
import { Gap, Skeleton, WaitButton } from '../../../ui/waits';
import { useInsets } from '../../../ui/insets';
import { heldText, useHeldText } from '../../../platform/held-text';

/** `.vm-msg`: her words in moss on the right, the conversation's on a raised bubble on the left. */
export function Bubble({ mine, dimmed, children, testID }: { mine?: boolean; dimmed?: boolean; children: string; testID?: string }) {
  const p = usePalette();
  return (
    <View
      testID={testID}
      style={{
        maxWidth: '82%',
        paddingVertical: 10,
        paddingHorizontal: 14,
        borderRadius: 18,
        marginBottom: 8,
        opacity: dimmed ? 0.7 : 1,
        ...(mine
          ? { alignSelf: 'flex-end', backgroundColor: p.moss, borderBottomRightRadius: 6 }
          : { alignSelf: 'flex-start', backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}`, borderBottomLeftRadius: 6 }),
      }}
    >
      <Text style={{ fontSize: 16, lineHeight: 22, color: mine ? p.onAccent : p.ink }}>{children}</Text>
    </View>
  );
}

/** `.vm-pick`: the kinds, the chosen one in moss on a tint. */
export function Kinds({ chips, onChoose }: { chips: readonly FormChip[]; onChoose: (kitId: string, form: string) => void }) {
  const p = usePalette();
  return (
    <View testID="tree-kinds" accessibilityRole="radiogroup" accessibilityLabel={es.newTree.form} style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 2, marginBottom: 12 }}>
      {chips.map((chip) => (
        <Pressable
          key={chip.key}
          testID={`tree-kind-${chip.key}`}
          accessibilityRole="radio"
          accessibilityLabel={chip.label}
          accessibilityState={{ checked: chip.pressed, disabled: chip.disabled }}
          disabled={chip.disabled}
          onPress={() => chip.kitId && chip.formId && onChoose(chip.kitId, chip.formId)}
          style={{
            minHeight: 36,
            paddingHorizontal: 14,
            borderRadius: 18,
            borderWidth: 1,
            justifyContent: 'center',
            borderColor: chip.pressed ? p.mossLine : p.line2,
            backgroundColor: chip.pressed ? p.mossTint : p.raised,
            opacity: chip.disabled ? 0.4 : 1,
          }}
        >
          <Text style={{ fontSize: 15, fontWeight: '500', color: chip.pressed ? p.mossInk : p.ink }}>{chip.label}</Text>
        </Pressable>
      ))}
    </View>
  );
}

/** The kinds until the kits are read: three pills of the same height. */
export function KindsGaps() {
  return (
    <Skeleton testID="gaps-kinds" style={{ marginTop: 2, marginBottom: 12 }}>
      <View style={{ flexDirection: 'row', gap: 6 }}>
        {[84, 108, 92].map((width) => (
          <Gap key={width} w={width} h={36} style={{ borderRadius: 18 }} />
        ))}
      </View>
    </Skeleton>
  );
}

/** The tree's name, which the engine needs before the first turn: the desktop's field, in the pill's shape. */
export function NameField({ value, onChange }: { value: string; onChange: (name: string) => void }) {
  const p = usePalette();
  return (
    <View style={{ marginBottom: 12 }}>
      <TextInput
        testID="tree-name"
        accessibilityLabel={es.newTree.name}
        placeholder={es.newTree.name}
        placeholderTextColor={p.ink3}
        value={value}
        onChangeText={onChange}
        style={{ minHeight: 44, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line2}`, fontSize: 16, color: p.ink }}
      />
      <Text style={{ marginTop: 4, marginHorizontal: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{es.newTree.nameHint}</Text>
    </View>
  );
}

/** A root a reply proposed: pending with its exact words and the two choices, or accepted as one quiet line. */
export function RootIdea({ card, onDecide }: { card: RootCard; onDecide: (index: number, decision: RootDecision) => void }) {
  const p = usePalette();
  if (card.decision === 'accepted') {
    return (
      <View testID={`tree-root-${card.index}`} style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginBottom: 8 }}>
        <Icon name={card.icon} size={16} color={p.moss} />
        <Text style={{ fontSize: 15, color: p.ink }}>{card.name}</Text>
        <Text style={{ fontSize: 13, color: p.ink3 }}>{`${card.typeLabel} · ${es.newTree.accepted}`}</Text>
      </View>
    );
  }
  return (
    <View testID={`tree-root-${card.index}`} style={{ maxWidth: '82%', padding: 12, paddingHorizontal: 14, marginBottom: 8, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Icon name={card.icon} size={16} color={p.moss} />
        <Text style={{ flexShrink: 1, fontSize: 15, fontWeight: '600', color: p.ink }}>{card.name}</Text>
        <Text style={{ fontSize: 13, color: p.ink3 }}>{card.typeLabel}</Text>
      </View>
      <Text testID={`tree-root-text-${card.index}`} style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{card.description}</Text>
      <View style={{ flexDirection: 'row', gap: 6, marginTop: 10 }}>
        <Btn small variant="secondary" label={es.newTree.accept} onPress={() => onDecide(card.index, 'accepted')} testID={`tree-root-accept-${card.index}`} />
        <Btn small variant="quiet" label={es.newTree.discard} onPress={() => onDecide(card.index, 'discarded')} testID={`tree-root-discard-${card.index}`} />
      </View>
    </View>
  );
}

/** One turn: her words, the line that says what the reply changed, the reply and the roots it proposed. */
export function Turn({ turn, at, onDecide }: { turn: ThreadTurn; at: number; onDecide: (index: number, decision: RootDecision) => void }) {
  const p = usePalette();
  return (
    <View testID={`tree-turn-${at}`}>
      <Bubble mine>{turn.question}</Bubble>
      {turn.activity ? (
        <View testID={`tree-activity-${at}`} style={{ flexDirection: 'row', alignItems: 'center', gap: 4, marginBottom: 4 }}>
          <Icon name="sprout" size={13} color={p.moss} />
          <Text style={{ fontSize: 13, color: p.ink3 }}>{turn.activity}</Text>
        </View>
      ) : null}
      <Bubble testID={`tree-answer-${at}`}>{turn.answer}</Bubble>
      {turn.roots.map((card) => (
        <RootIdea key={card.index} card={card} onDecide={onDecide} />
      ))}
    </View>
  );
}

/** What waits for the Mac, each with its state under it, as the chat shows it. */
export function Waiting({ items, onDiscard, onRetry }: { items: readonly Queued[]; onDiscard: (id: string) => void; onRetry: (id: string) => void }) {
  const p = usePalette();
  return (
    <>
      {items.map((item) => (
        <View key={item.id} testID={`tree-queued-${item.id}`} style={{ alignItems: 'flex-end', marginBottom: 8 }}>
          <Bubble mine dimmed>{item.text}</Bubble>
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
            <Icon name="clock" size={13} color={p.ink3} />
            <Text testID={`tree-queued-state-${item.id}`} style={{ fontSize: 13, color: p.ink3 }}>{queueState(item)}</Text>
            <Pressable accessibilityRole="button" accessibilityLabel={aiWords.discard} hitSlop={8} onPress={() => onDiscard(item.id)}>
              <Text style={{ fontSize: 13, color: p.moss }}>{aiWords.discard}</Text>
            </Pressable>
            {item.state === 'refused' ? (
              <Pressable accessibilityRole="button" accessibilityLabel={aiWords.retry} hitSlop={8} onPress={() => onRetry(item.id)}>
                <Text style={{ fontSize: 13, color: p.moss }}>{aiWords.retry}</Text>
              </Pressable>
            ) : null}
          </View>
        </View>
      ))}
    </>
  );
}

/** `.vm-card`: how the tree would start, with «Crear el árbol» and «Seguir hablando». Its text opens the Semilla and the roots. */
export function StartCard({ title, line, canCreate, saving, onCreate, onTalk, onOpen }: { title: string; line: string; canCreate: boolean; saving: boolean; onCreate: Work; onTalk: () => void; onOpen: () => void }) {
  const p = usePalette();
  return (
    <View testID="tree-start" style={{ marginTop: 4, backgroundColor: p.raised, borderRadius: 12, paddingVertical: 14, paddingHorizontal: 16, boxShadow: `0 0 0 1px ${p.line}` }}>
      <Pressable testID="tree-start-open" accessibilityRole="button" accessibilityLabel={`${title}. ${line}. ${es.newTree.side}`} onPress={onOpen}>
        <Text style={{ fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>{title}</Text>
        <Text style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{line}</Text>
      </Pressable>
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 12 }}>
        <WaitButton small label={es.newTree.create} doing={words.creating} work={onCreate} disabled={!canCreate} busy={saving} testID="tree-create" />
        <Btn small variant="secondary" label={words.keepTalking} onPress={onTalk} testID="tree-keep-talking" />
      </View>
    </View>
  );
}

/** `.vm-input`: the pill she writes or dictates in; the keyboard's own dictation is behind the microphone. */
/** `hold` names the conversation: what she has not sent is kept for it when the window changes width and the screen is drawn again. */
export function Composer({ onSend, disabled, focusRef, hold }: { onSend: (text: string) => Promise<boolean>; disabled: boolean; focusRef: React.RefObject<{ focus: () => void } | null>; hold: string }) {
  const p = usePalette();
  const [text, setText] = useHeldText(hold);
  const input = useRef<React.ComponentRef<typeof TextInput>>(null);
  focusRef.current = { focus: () => input.current?.focus() };
  const ready = text.trim() !== '' && !disabled;
  // Sent, her words leave the field; what she added while they were on their way stays.
  const send = () => void onSend(text).then((sent) => sent && heldText(hold) === text && setText(''));
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 44, paddingLeft: 16, paddingRight: 6, borderRadius: 22, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line2}` }}>
      <TextInput
        ref={input}
        testID="tree-input"
        accessibilityLabel={es.newTree.yourReply}
        placeholder={words.placeholder}
        placeholderTextColor={p.ink3}
        value={text}
        onChangeText={setText}
        multiline
        style={{ flex: 1, maxHeight: 110, paddingVertical: 10, fontSize: 16, color: p.ink }}
      />
      {ready ? (
        <Pressable
          testID="tree-send"
          accessibilityRole="button"
          accessibilityLabel={es.newTree.send}
          onPress={send}
          style={{ width: 36, height: 36, borderRadius: 18, alignItems: 'center', justifyContent: 'center', backgroundColor: p.moss }}
        >
          <Icon name="arrow-up" size={20} color={p.onAccent} />
        </Pressable>
      ) : (
        <Pressable testID="tree-dictate" accessibilityRole="button" accessibilityLabel={words.dictate} onPress={() => input.current?.focus()} style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}>
          <Icon name="mic" size={22} color={p.ink2} />
        </Pressable>
      )}
    </View>
  );
}

/** A field of the Semilla: her words, or the reply's in moss on a tint until the next turn or until she writes in it. */
export function ZeedField({ field, value, changed, onEdit }: { field: ZeedField; value: string; changed: boolean; onEdit: (field: ZeedField, value: string) => void }) {
  const p = usePalette();
  return (
    <View style={{ marginBottom: 12 }}>
      <Eyebrow>{es.newTree[field]}</Eyebrow>
      <TextInput
        testID={`tree-zeed-${field}`}
        accessibilityLabel={es.newTree[field]}
        placeholder={es.newTree.undecided}
        placeholderTextColor={p.ink3}
        value={value}
        onChangeText={(text) => onEdit(field, text)}
        multiline
        autoCorrect={false}
        style={{ marginTop: 6, minHeight: 44, paddingVertical: 10, paddingHorizontal: 12, borderRadius: 10, fontSize: 16, lineHeight: 22, color: changed ? p.mossInk : p.ink, backgroundColor: changed ? p.mossTint : p.sunk }}
      />
    </View>
  );
}

export function ZeedFields({ zeed, fields = FIELDS, changed, onEdit }: { zeed: Zeed; fields?: readonly ZeedField[]; changed: readonly ZeedField[]; onEdit: (field: ZeedField, value: string) => void }) {
  return (
    <>
      {fields.map((field) => (
        <ZeedField key={field} field={field} value={zeed[field]} changed={changed.includes(field)} onEdit={onEdit} />
      ))}
    </>
  );
}

/** The sheet «Semilla y raíces»: the desktop's side of the conversation, where the Semilla is written and the roots decided. */
export function SeedSheet({ visible, onClose, children }: { visible: boolean; onClose: () => void; children: ReactNode }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <AppModal visible={visible} animationType="slide" presentationStyle="pageSheet" onRequestClose={onClose}>
      <View testID="tree-seed-sheet" style={{ flex: 1, backgroundColor: p.window }}>
        <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 16, gap: 8 }}>
          <Icon name="sprout" size={20} color={p.moss} />
          <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{es.newTree.zeed}</Text>
          <Text style={{ fontSize: 13, color: p.ink3 }}>{es.newTree.editable}</Text>
          <View style={{ flex: 1 }} />
          <Pressable testID="tree-seed-close" accessibilityRole="button" accessibilityLabel={words.sheetClose} onPress={onClose} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 4 }}>
            <Text style={{ fontSize: 17, fontWeight: '600', color: p.moss }}>{words.sheetClose}</Text>
          </Pressable>
        </View>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: Math.max(insets.bottom, 16) }}>{children}</ScrollView>
      </View>
    </AppModal>
  );
}
