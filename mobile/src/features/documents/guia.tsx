// P19 Guía de práctica: what she practises now, what a reader said, the list before publishing and what is already hers. «Dar por asentado»
// and ticking an item are the two edits the desktop's view makes to the guide; «Añadir lo que te dicen» waits for the Mac's editor.
import { KiButton } from '@kimen/react-native/ki-button';
import { Alert, Pressable, Text, View } from 'react-native';

import { docCopy, type GuideModel, type PracticeModel } from './docs';
import { usePalette, withAlpha } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Sec, prose } from '../../ui/kit';
import { DocHead, H1, Notes, Wrap, useWide } from './chrome';
import { es, fill } from '@ui/copy/es';

const copy = es.guideView;

/** `.vm-sq9`: one square for each of the last parts; filled where the practice log names the thing. */
function Squares({ trace, size = 14 }: { trace: readonly boolean[]; size?: number }) {
  const p = usePalette();
  return (
    <View accessible accessibilityLabel={trace.filter(Boolean).length + ' / ' + trace.length} style={{ flexDirection: 'row', gap: 3 }}>
      {trace.map((on, at) => (
        <View key={at} style={{ width: size, height: size, borderRadius: 3, backgroundColor: on ? p.moss : p.raised, boxShadow: on ? undefined : `inset 0 0 0 1.5px ${p.moss3}` }} />
      ))}
    </View>
  );
}

function Example({ label, text, good }: { label: string; text: string; good?: boolean }) {
  const p = usePalette();
  const wide = useWide();
  const ink = good ? p.moss : p.ink3;
  return (
    <View style={{ flex: 1, padding: 8, paddingHorizontal: 10, borderRadius: 8, backgroundColor: p.raised }}>
      {/* `.dg-ex span`: the iPad's board marks each example with its sign; the iPhone's names it only. */}
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4, marginBottom: 2 }}>
        {wide ? <Icon name={good ? 'check' : 'x'} size={12} color={ink} /> : null}
        <Text style={{ fontSize: 11, fontWeight: '600', color: ink }}>{label}</Text>
      </View>
      <Text style={[prose(false), { fontSize: 14, lineHeight: 20, color: p.inkSoft }]}>{text}</Text>
    </View>
  );
}

function confirmSettle(title: string, onSettle: () => void) {
  Alert.alert(fill(copy.settleQuestion, { title }), copy.settleBody, [
    { text: copy.cancel, style: 'cancel' },
    { text: copy.settleConfirm, onPress: onSettle },
  ]);
}

function Focus({ item, onSettle }: { item: PracticeModel; onSettle: (blockId: string) => void }) {
  const p = usePalette();
  const wide = useWide();
  return (
    <View testID="practice-now" style={{ flex: wide ? 1.4 : undefined, gap: 8, padding: wide ? 20 : 14, paddingHorizontal: wide ? 22 : 16, borderRadius: 14, backgroundColor: p.mossWash, boxShadow: `0 0 0 1px ${withAlpha(p.mossRgb, 0.14)}` }}>
      <Text style={{ fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.moss }}>{item.eyebrow}</Text>
      <Text accessibilityRole="header" style={[prose(true, wide ? 26 : 23), { fontSize: wide ? 26 : 23, lineHeight: wide ? 32 : 29, color: p.ink }]}>{item.title}</Text>
      <Text style={[prose(false), { fontSize: wide ? 16 : 15, lineHeight: wide ? 24 : 22, color: p.inkSoft }]}>{item.text}</Text>
      {item.not || item.so ? (
        <View style={{ flexDirection: 'row', gap: wide ? 8 : 6, marginTop: 4 }}>
          {item.not ? <Example label={copy.not} text={item.not} /> : null}
          {item.so ? <Example label={copy.so} text={item.so} good /> : null}
        </View>
      ) : null}
      <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 10, marginTop: wide ? 'auto' : 4, paddingTop: wide ? 10 : 6 }}>
        {item.trace ? <Squares trace={item.trace} /> : null}
        {item.worked ? <Text style={{ flexShrink: 1, fontSize: wide ? 12 : 13, color: p.ink2 }}>{wide ? item.worked : item.worked.replace('Lo trabajaste en ', '')}</Text> : null}
        {wide ? (
          <View style={{ marginLeft: 'auto' }}>
            <KiButton variant="quaternary" size="xs" onClick={() => confirmSettle(item.title, () => onSettle(item.blockId))} testID="settle">
              {copy.settle}
            </KiButton>
          </View>
        ) : (
          <Pressable accessibilityRole="button" onPress={() => confirmSettle(item.title, () => onSettle(item.blockId))} testID="settle" hitSlop={8} style={{ marginLeft: 'auto' }}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{copy.settle}</Text>
          </Pressable>
        )}
      </View>
    </View>
  );
}

function Checks({ model, onCheck }: { model: NonNullable<GuideModel['checklist']>; onCheck: (blockId: string, item: number, checked: boolean) => void }) {
  const p = usePalette();
  const wide = useWide();
  return (
    <View testID="checklist" style={wide ? undefined : { backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
      {model.items.map((item, at) => {
        const on = item.checked === true;
        return (
          <Pressable
            key={item.text}
            accessibilityRole="checkbox"
            accessibilityState={{ checked: on, disabled: item.checked === null }}
            disabled={item.checked === null}
            onPress={() => onCheck(model.blockId, at, !on)}
            testID={`check-${at}`}
            style={{ minHeight: wide ? undefined : 44, flexDirection: 'row', alignItems: 'flex-start', gap: wide ? 10 : 12, paddingVertical: wide ? 7 : 10, paddingHorizontal: wide ? 0 : 16, borderTopWidth: at > 0 && wide ? 1 : 0, borderTopColor: p.line }}
          >
            {!wide && at > 0 ? <View style={{ position: 'absolute', top: 0, left: 52, right: 0, height: 1, backgroundColor: p.line }} /> : null}
            {item.checked === null ? null : (
              <View style={{ width: wide ? 14 : 24, height: wide ? 14 : 24, marginTop: wide ? 3 : 0, borderRadius: wide ? 4 : 6, borderWidth: 2, borderColor: on ? p.moss : p.line2, backgroundColor: on ? p.moss : 'transparent', alignItems: 'center', justifyContent: 'center' }}>
                {on ? <Icon name="check" size={wide ? 9 : 14} color={p.onAccent} /> : null}
              </View>
            )}
            <View style={{ flex: 1 }}>
              <Text style={{ fontSize: wide ? 13 : 16, lineHeight: wide ? 19 : 22, color: p.ink }}>{item.text}</Text>
              {wide && item.note ? <Text style={{ fontSize: 12, color: p.ink3 }}>{item.note}</Text> : null}
            </View>
          </Pressable>
        );
      })}
    </View>
  );
}

export interface GuiaProps {
  readonly model: GuideModel;
  readonly onSettle: (blockId: string) => void;
  readonly onCheck: (blockId: string, item: number, checked: boolean) => void;
}

export function Guia({ model, onSettle, onCheck }: GuiaProps) {
  const p = usePalette();
  const wide = useWide();
  if (!wide) {
    return (
      <View testID="guia">
        <DocHead icon="target">{model.space}</DocHead>
        <H1>{copy.title}</H1>
        {model.main ? <Focus item={model.main} onSettle={onSettle} /> : <Text style={{ fontSize: 15, color: p.ink3 }}>{docCopy.empty}</Text>}
        {model.checklist ? (
          <>
            <Sec>{copy.before}</Sec>
            <Checks model={model.checklist} onCheck={onCheck} />
          </>
        ) : null}
        {model.settled.length ? (
          <>
            <Sec>{copy.have}</Sec>
            <View style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
              {model.settled.map((item, at) => (
                <View key={item.blockId} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
                  {at > 0 ? <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} /> : null}
                  <Text style={{ flex: 1, fontSize: 17, lineHeight: 22, color: p.ink }}>{item.title}</Text>
                  <Text style={{ fontSize: 15, color: p.ink3 }}>{copy.settled.toLocaleLowerCase('es')}</Text>
                </View>
              ))}
            </View>
          </>
        ) : null}
        <Notes notes={model.notes} />
      </View>
    );
  }
  return (
    <Wrap max={1040}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Icon name="target" size={14} color={p.moss} />
        <Text style={{ fontSize: 13, color: p.ink3 }}>{model.space}</Text>
        <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{copy.reminder}</Text>
      </View>
      <Text accessibilityRole="header" style={[prose(true, 32), { marginTop: 2, fontSize: 32, lineHeight: 40, color: p.ink }]}>{copy.title}</Text>
      <View style={{ marginTop: 14, flexDirection: 'row', gap: 16, alignItems: 'stretch' }}>
        {model.main ? <Focus item={model.main} onSettle={onSettle} /> : null}
        <View style={{ flex: 1, gap: 12 }}>
          {model.also.map((item) => (
            <View key={item.blockId} style={{ padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
              <Text style={{ fontSize: 11, fontWeight: '600', letterSpacing: 0.44, textTransform: 'uppercase', color: p.ink3 }}>{item.eyebrow}</Text>
              <Text style={[prose(), { marginTop: 4, fontSize: 18, lineHeight: 24, color: p.ink }]}>{item.title}</Text>
              <Text style={{ marginTop: 4, fontSize: 13, lineHeight: 19, color: p.ink2 }}>{item.text}</Text>
              {item.trace ? (
                <View style={{ marginTop: 8, flexDirection: 'row', alignItems: 'center', gap: 10 }}>
                  <Squares trace={item.trace} size={12} />
                  {item.workedShort ? <Text style={{ fontSize: 12, color: p.ink2 }}>{item.workedShort}</Text> : null}
                </View>
              ) : null}
            </View>
          ))}
          {model.quote ? (
            <View style={{ padding: 14, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.leaf }}>
              <Text style={[prose(false), { fontSize: 17, lineHeight: 25, color: p.ink }]}>{model.quote.text}</Text>
              <Text style={{ marginTop: 6, fontSize: 12, color: p.ink2 }}>{model.quote.who}</Text>
            </View>
          ) : null}
        </View>
      </View>
      <View style={{ marginTop: 16, flexDirection: 'row', gap: 16, alignItems: 'flex-start' }}>
        {model.checklist ? (
          <View style={{ flex: 1, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
              {copy.before} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.beforeHint}</Text>
            </Text>
            <View style={{ marginTop: 8 }}>
              <Checks model={model.checklist} onCheck={onCheck} />
            </View>
          </View>
        ) : null}
        {model.settled.length || model.current ? (
          <View style={{ flex: 1, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
              {copy.have} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.haveHint}</Text>
            </Text>
            <View style={{ marginTop: 8 }}>
              {model.current ? <History title={model.current.title} line={copy.inProgress} range={model.current.since} open first last={model.settled.length === 0} /> : null}
              {model.settled.map((item, at) => (
                <History key={item.blockId} title={item.title} line={item.line} range={item.range} last={at === model.settled.length - 1} />
              ))}
            </View>
          </View>
        ) : null}
      </View>
      <Notes notes={model.notes} />
    </Wrap>
  );
}

/** `.dg-hist`: a line of what she has practised, joined to the next by a thread. */
function History({ title, line, range, open, first, last }: { title: string; line: string; range: string; open?: boolean; first?: boolean; last: boolean }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 10, paddingVertical: 6 }}>
      <View style={{ width: 12, alignItems: 'center' }}>
        {!(first && last) ? <View style={{ position: 'absolute', top: first ? 10 : 0, bottom: last ? undefined : 0, height: last ? 10 : undefined, width: 2, backgroundColor: p.line }} /> : null}
        <View style={{ marginTop: 4, width: 12, height: 12, borderRadius: 6, borderWidth: 2, borderColor: p.moss, backgroundColor: open ? p.raised : p.moss }} />
      </View>
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink }}>{title}</Text>
        <Text style={{ fontSize: 12, color: p.ink3 }}>{line}</Text>
      </View>
      <Text style={{ fontSize: 12, color: p.ink3 }}>{range}</Text>
    </View>
  );
}

