// P19 Tono: how the work sounds. The three layers, the four dials (dragging one is the edit the desktop's view makes to its paragraph),
// how each head narrates and what Comprobar watches for. «Proponer un ejemplo» needs the AI, which runs on the Mac.
import { useRef, useState, type ElementRef } from 'react';
import { PanResponder, Pressable, ScrollView, Text, View, useWindowDimensions, type AccessibilityActionEvent } from 'react-native';

import { dialValueAt, docCopy, type DialModel, type HeadModel, type RuleModel, type ToneModel } from './docs';
import { fullRow } from '../../platform/layout';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Sec, prose, proseItalic } from '../../ui/kit';
import { DocHead, H1, Ini, Notes, Wrap, toneOf, useWide } from './chrome';
import { es } from '@ui/copy/es';

const copy = es.toneView;

/** What lets VoiceOver move a control a step up or down. */
const adjusting = (step: (by: number) => void) => ({
  accessibilityRole: 'adjustable' as const,
  accessibilityActions: [{ name: 'decrement' }, { name: 'increment' }],
  onAccessibilityAction: (event: AccessibilityActionEvent) => step(event.nativeEvent.actionName === 'increment' ? 1 : -1),
});

/** `.dn-track`: a dial. A touch anywhere on the track, or a drag along it, gives the nearest step; the value is written when she lets go. */
function Dial({ dial, scale, onSet }: { dial: DialModel; scale: number; onSet: (blockId: string, value: number) => void }) {
  const p = usePalette();
  const wide = useWide();
  const [width, setWidth] = useState(0);
  const [live, setLive] = useState<number | null>(null);
  const shown = live ?? dial.value;
  const percent = shown === null ? 0 : Math.round((shown / scale) * 1000) / 10;
  const track = useRef<ElementRef<typeof View>>(null);
  const left = useRef(0);
  const widthRef = useRef(0);
  widthRef.current = width;
  const draft = useRef<number | null>(null);
  const blockId = dial.blockId;
  const move = (pageX: number) => {
    const value = dialValueAt(pageX - left.current, widthRef.current, scale);
    if (value !== draft.current) {
      draft.current = value;
      setLive(value);
    }
  };
  /** A step of VoiceOver, which stops at the ends of the scale. */
  const step = (block: string, by: number) => {
    const value = Math.min(Math.max((dial.value ?? 0) + by, 0), scale);
    if (value !== dial.value) onSet(block, value);
  };
  const responder = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderTerminationRequest: () => false,
      onPanResponderGrant: (event) => {
        const pageX = event.nativeEvent.pageX;
        // The track's place in the window is read once, as the touch starts: every later move is measured against it.
        track.current?.measureInWindow((x, _y, w) => {
          left.current = x;
          widthRef.current = w;
          move(pageX);
        });
      },
      onPanResponderMove: (event) => move(event.nativeEvent.pageX),
      onPanResponderRelease: () => {
        const value = draft.current;
        draft.current = null;
        setLive(null);
        if (value !== null && blockId) onSet(blockId, value);
      },
      onPanResponderTerminate: () => {
        draft.current = null;
        setLive(null);
      },
    }),
  ).current;
  const knob = wide ? 16 : 22;
  return (
    <View testID={`dial-${dial.name}`} style={{ paddingVertical: wide ? 0 : 12, paddingHorizontal: wide ? 0 : 16, flex: wide ? 1 : undefined, minWidth: wide ? 280 : undefined }}>
      <Text style={{ fontSize: wide ? 13 : 15, lineHeight: wide ? 18 : 20, fontWeight: '600', color: p.ink }}>{dial.name}</Text>
      <View
        ref={track}
        accessible
        accessibilityLabel={dial.name}
        accessibilityValue={{ min: 0, max: scale, now: shown ?? 0 }}
        {...(blockId ? adjusting((by) => step(blockId, by)) : {})}
        onLayout={(event) => setWidth(event.nativeEvent.layout.width)}
        {...(blockId ? responder.panHandlers : {})}
        style={{ height: 30, justifyContent: 'center', marginVertical: 2 }}
      >
        <View style={{ height: 6, borderRadius: 3, backgroundColor: p.sunk }}>
          {shown === null ? null : <View style={{ position: 'absolute', left: 0, top: 0, bottom: 0, width: `${percent}%`, borderRadius: 3, backgroundColor: p.moss3 }} />}
        </View>
        {shown === null ? null : (
          <View
            style={{ position: 'absolute', top: 15 - knob / 2, left: `${percent}%`, marginLeft: -knob / 2, width: knob, height: knob, borderRadius: knob / 2, backgroundColor: p.raised, boxShadow: `0 0 0 2px ${p.moss}, 0 1px 3px rgba(${p.shadowRgb}, 0.2)` }}
          />
        )}
      </View>
      <View style={{ flexDirection: 'row', justifyContent: 'space-between' }}>
        <Text style={{ fontSize: wide ? 11 : 12, color: p.ink3 }}>{dial.low}</Text>
        <Text style={{ fontSize: wide ? 11 : 12, color: p.ink3 }}>{dial.high}</Text>
      </View>
      {dial.text ? <Text style={{ marginTop: wide ? 4 : 6, fontSize: wide ? 12 : 14, lineHeight: wide ? 17 : 19, color: p.ink2 }}>{dial.text}</Text> : null}
    </View>
  );
}

function Layers({ model, onVoice }: { model: ToneModel; onVoice: () => void }) {
  const p = usePalette();
  const wide = useWide();
  const { width } = useWindowDimensions();
  const icons = { work: 'sprout', voice: 'feather', craft: 'book-marked' } as const;
  if (wide) {
    return (
      <View style={{ width: fullRow(width) ? 300 : undefined, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
        <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
          {copy.layers} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.layersHint}</Text>
        </Text>
        <View style={{ marginTop: 12, gap: 6 }}>
          {model.layers.map((layer) => {
            const current = layer.key === 'work';
            return (
              <Pressable key={layer.key} accessibilityRole={layer.key === 'voice' ? 'button' : undefined} disabled={layer.key !== 'voice'} onPress={onVoice} testID={`layer-${layer.key}`} style={{ flexDirection: 'row', alignItems: 'center', gap: 10, padding: 10, paddingHorizontal: 12, borderRadius: 8, backgroundColor: current ? p.mossTint : p.panel, boxShadow: current ? `inset 0 0 0 1px ${p.mossLine}` : undefined }}>
                <Icon name={icons[layer.key]} size={16} color={current ? p.mossInk : p.ink3} />
                <View style={{ flex: 1 }}>
                  <Text style={{ fontSize: 13, lineHeight: 18, fontWeight: '600', color: current ? p.mossInk : p.ink }}>{layer.title}</Text>
                  <Text style={{ fontSize: 11, color: p.ink3 }}>{layer.line}</Text>
                </View>
              </Pressable>
            );
          })}
        </View>
      </View>
    );
  }
  return (
    <View testID="layers" style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
      {model.layers.map((layer, at) => {
        const current = layer.key === 'work';
        return (
          <Pressable key={layer.key} accessibilityRole={layer.key === 'voice' ? 'button' : undefined} accessibilityState={{ selected: current }} disabled={layer.key !== 'voice'} onPress={onVoice} testID={`layer-${layer.key}`} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12, backgroundColor: current ? p.mossTint : 'transparent' }}>
            {at > 0 ? <View style={{ position: 'absolute', top: 0, left: 52, right: 0, height: 1, backgroundColor: p.line }} /> : null}
            <Icon name={icons[layer.key]} size={22} color={p.moss} />
            <Text style={{ flex: 1, fontSize: 17, color: p.ink }}>{layer.title}</Text>
            {current ? <Text style={{ fontSize: 15, color: p.ink3 }}>{docCopy.leads}</Text> : layer.key === 'voice' ? <Icon name="chevron-right" size={16} color={p.ink4} /> : null}
          </Pressable>
        );
      })}
    </View>
  );
}

function Head({ head, wide }: { head: HeadModel; wide: boolean }) {
  const p = usePalette();
  const t = toneOf(p, head.tone);
  const { width } = useWindowDimensions();
  // Four abreast in the landscape board's row, two abreast upright: a basis, not `flex: 1`, so the rows wrap with their real height.
  return (
    <View testID={`head-${head.blockId}`} style={{ width: wide ? undefined : 250, flexGrow: wide ? 1 : undefined, flexBasis: wide ? (fullRow(width) ? 200 : 300) : undefined, gap: wide ? 8 : 4, padding: wide ? 14 : 12, paddingHorizontal: wide ? 14 : 14, borderRadius: 12, backgroundColor: p.raised, borderTopWidth: 3, borderTopColor: t.ink, boxShadow: `0 0 0 1px ${p.line}` }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        {wide ? <Ini text={head.initials} tone={head.tone} size={24} /> : null}
        <Text style={{ fontSize: wide ? 14 : 15, fontWeight: '600', color: p.ink }}>{head.name}</Text>
      </View>
      {head.lines.length ? (
        wide ? (
          <View style={{ gap: 4 }}>
            {head.lines.map((line) => (
              <View key={line} style={{ flexDirection: 'row', gap: 6 }}>
                <View style={{ marginTop: 3 }}>
                  <Icon name="check" size={12} color={p.ink3} />
                </View>
                <Text style={{ flex: 1, fontSize: 12, lineHeight: 17, color: p.ink2 }}>{line}</Text>
              </View>
            ))}
          </View>
        ) : (
          <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink2 }}>{head.lines.join(' ')}</Text>
        )
      ) : null}
      {head.example ? (
        <Text style={[prose(false), { marginTop: wide ? 'auto' : 4, padding: wide ? 8 : 8, paddingHorizontal: 10, borderRadius: 6, backgroundColor: p.panel, fontSize: wide ? 13 : 14, lineHeight: wide ? 19 : 20, color: p.inkSoft, overflow: 'hidden' }]}>{head.example}</Text>
      ) : (
        <Text style={{ marginTop: 4, fontSize: 12, color: p.ink4 }}>{`${copy.propose} · ${docCopy.waitsForMac.toLocaleLowerCase('es')}`}</Text>
      )}
    </View>
  );
}

function Rules({ title, icon, rules, moss }: { title: string; icon: string; rules: readonly RuleModel[]; moss?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ flex: 1, minWidth: 240, padding: 12, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.panel }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginBottom: 6 }}>
        <Icon name={icon} size={14} color={moss ? p.moss : p.ink2} />
        <Text style={{ fontSize: 12, fontWeight: '600', color: moss ? p.moss : p.ink }}>{title}</Text>
      </View>
      {rules.map((rule) => (
        <View key={rule.text} style={{ flexDirection: 'row', gap: 8, paddingVertical: 3 }}>
          <Text style={{ flex: 1, fontSize: 13, lineHeight: 20, color: p.ink2 }}>{rule.text}</Text>
          {rule.found ? <Text style={{ fontSize: 11, color: p.ink3 }}>{rule.found}</Text> : null}
        </View>
      ))}
    </View>
  );
}

export function Tono({ model, work, onDial, onVoice }: { model: ToneModel; work: string; onDial: (blockId: string, value: number) => void; onVoice: () => void }) {
  const p = usePalette();
  const wide = useWide();
  const { width } = useWindowDimensions();
  const [all, setAll] = useState(false);
  // The desktop shows its first heads and «Ver las N» the rest: four on the iPad's page, two on the iPhone's, as their boards draw.
  const first = wide ? 4 : 2;
  const shownHeads = all ? model.heads : model.heads.slice(0, first);
  const seeAll = model.heads.length > first;
  const dials = (
    <View testID="dials" style={wide ? { flex: 1, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` } : { backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
      {wide ? (
        <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
          {copy.dials} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.dialsHint}</Text>
        </Text>
      ) : null}
      <View style={wide ? { marginTop: 12, flexDirection: 'row', flexWrap: 'wrap', columnGap: 28, rowGap: 16 } : undefined}>
        {model.dials.map((dial, at) => (
          <View key={dial.name} style={wide ? { flexBasis: '45%', flexGrow: 1 } : undefined}>
            {!wide && at > 0 ? <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} /> : null}
            <Dial dial={dial} scale={model.scale} onSet={onDial} />
          </View>
        ))}
      </View>
    </View>
  );
  const heads = model.heads.length ? (
    <>
      {wide ? (
        <View style={{ marginTop: 20, marginBottom: 10, flexDirection: 'row', alignItems: 'baseline', gap: 10 }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
            {copy.heads} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.headsHint}</Text>
          </Text>
          {seeAll ? (
            <Pressable accessibilityRole="button" onPress={() => setAll(!all)} style={{ marginLeft: 'auto' }} testID="see-heads">
              <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{all ? copy.seeFewer : copy.seeAll.replace('{n}', String(model.heads.length))}</Text>
            </Pressable>
          ) : null}
        </View>
      ) : (
        <Sec more={seeAll ? (all ? copy.seeFewer : copy.seeAll.replace('{n}', String(model.heads.length))) : undefined} onMore={() => setAll(!all)} testID="see-heads">
          {copy.heads}
        </Sec>
      )}
      {wide ? (
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 10 }}>
          {shownHeads.map((head) => (
            <Head key={head.blockId} head={head} wide />
          ))}
        </View>
      ) : (
        <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8, paddingHorizontal: 16 }} style={{ marginHorizontal: -16 }} testID="heads">
          {shownHeads.map((head) => (
            <Head key={head.blockId} head={head} wide={false} />
          ))}
        </ScrollView>
      )}
    </>
  ) : null;
  const rules =
    model.yes || model.never ? (
      <>
        {wide ? (
          <Text style={{ marginTop: 20, marginBottom: 10, fontSize: 14, fontWeight: '600', color: p.ink }}>
            {copy.rules} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.rulesHint}</Text>
          </Text>
        ) : (
          <Sec>{copy.rules}</Sec>
        )}
        <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 10 }}>
          {model.yes ? <Rules title={copy.yes} icon="circle-check" moss rules={model.yes} /> : null}
          {model.never ? <Rules title={copy.never} icon="circle-minus" rules={model.never} /> : null}
        </View>
      </>
    ) : null;
  if (wide) {
    return (
      <Wrap max={1040}>
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          <Icon name="audio-lines" size={14} color={p.moss} />
          <Text style={{ fontSize: 13, color: p.ink3 }}>{copy.eyebrow}</Text>
          <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{model.updated}</Text>
        </View>
        <Text accessibilityRole="header" style={[prose(true, 32), { marginTop: 2, fontSize: 32, lineHeight: 40, color: p.ink }]}>
          {copy.title}
          {work ? <Text style={proseItalic()}>{` ${work}`}</Text> : null}
        </Text>
        <View style={{ marginTop: 14, flexDirection: fullRow(width) ? 'row' : 'column', gap: 16, alignItems: 'stretch' }}>
          <Layers model={model} onVoice={onVoice} />
          {dials}
        </View>
        {heads}
        {rules}
        <Notes notes={model.notes} />
      </Wrap>
    );
  }
  return (
    <View testID="tono">
      <DocHead icon="audio-lines">{copy.eyebrow}</DocHead>
      <H1>{copy.title}</H1>
      <Layers model={model} onVoice={onVoice} />
      <Sec>{copy.dials.replace('El tono en cuatro diales', 'Cuatro diales')}</Sec>
      {dials}
      {heads}
      {rules}
      <Notes notes={model.notes} />
    </View>
  );
}
