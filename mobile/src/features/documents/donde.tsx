// P19 Dónde estamos: the day, the part that is next, the run of the work, the calendar, what came out and was decided, and what is
// pending. The engine computes every value on the author's clock; this only names it. «Seguir escribiendo» opens the part; nothing here
// is edited, and the paragraphs the view does not use stay under «Sin clasificar».
import { discoveries } from '@ui/copy/discoveries';
import type { EarlyName } from '@ui/rules/story/discoveries';
import { KiButton } from '@kimen/react-native/ki-button';
import { Pressable, Text, View } from 'react-native';

import type { WhereModel } from './docs';
import { usePalette, withAlpha } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Eyebrow, Foot, Sec, prose } from '../../ui/kit';
import { DocHead, H1, Notes, Wrap, useWide } from './chrome';
import { titleCap } from '../../ui/title-cap';
import { es } from '@ui/copy/es';

const copy = es.whereView;

export interface DondeProps {
  readonly model: WhereModel;
  /** What a part names before it is explained (E160). */
  readonly early?: readonly EarlyName[];
  readonly onWrite: (branchId: string) => void;
  readonly onOutline: (outlineId: string) => void;
  readonly onDecisions: () => void;
  readonly onPractice: () => void;
}

function Next({ model, onWrite }: { model: NonNullable<WhereModel['today']>; onWrite: (id: string) => void }) {
  const p = usePalette();
  const wide = useWide();
  return (
    <View testID="where-next" style={{ flex: wide ? 1 : undefined, gap: 6, padding: wide ? 20 : 14, paddingHorizontal: wide ? 22 : 16, borderRadius: 14, backgroundColor: p.mossWash, boxShadow: `0 0 0 1px ${withAlpha(p.mossRgb, 0.14)}` }}>
      <Eyebrow color={p.moss}>{copy.next}</Eyebrow>
      <Text accessibilityRole="header" style={[prose(true, wide ? 26 : 24), { fontSize: wide ? 26 : 24, lineHeight: wide ? 32 : 30, color: p.ink }]}>{model.title}</Text>
      {model.line ? <Text style={[prose(false), { fontSize: wide ? 16 : 15, lineHeight: wide ? 24 : 22, color: p.inkSoft }]}>{model.line}</Text> : null}
      <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginTop: wide ? 14 : 6 }}>
        {wide ? (
          // The iPad's board draws the Mac's Kimen buttons here; the iPhone's, its own touch buttons.
          <>
            <KiButton variant="primary" size="sm" onClick={() => onWrite(model.branchId)} testID="keep-writing">
              {copy.keepWriting}
            </KiButton>
            <KiButton variant="secondary" size="sm" onClick={() => onWrite(model.branchId)} testID="prepare">
              {model.prepare}
            </KiButton>
          </>
        ) : (
          <>
            <Btn small label={copy.keepWriting} onPress={() => onWrite(model.branchId)} testID="keep-writing" />
            <Btn small variant="secondary" label={model.prepare.split(' ')[0] ?? model.prepare} onPress={() => onWrite(model.branchId)} testID="prepare" />
          </>
        )}
        {wide && model.words ? <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{model.words}</Text> : null}
      </View>
    </View>
  );
}

function Season({ season, onOutline }: { season: NonNullable<WhereModel['season']>; onOutline: (id: string) => void }) {
  const p = usePalette();
  return (
    <View testID="where-season" style={{ width: 380, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
        {season.heading} {season.meta ? <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{season.meta}</Text> : null}
      </Text>
      <View style={{ marginTop: 14, marginBottom: 8, flexDirection: 'row', alignItems: 'center' }}>
        {season.stops.map((stop, at) => (
          <View key={stop.id} style={{ flex: 1, alignItems: 'center', justifyContent: 'center' }}>
            {at > 0 ? <View style={{ position: 'absolute', left: '-50%', right: '50%', height: 2, backgroundColor: stop.reached ? p.moss : p.line2 }} /> : null}
            <View style={{ width: 20, height: 20, borderRadius: 10, borderWidth: 2, borderColor: stop.shape === 'no' ? p.line2 : p.moss, backgroundColor: stop.shape === 'pub' ? p.moss : stop.shape === 'bor' ? p.mossTint : p.raised, alignItems: 'center', justifyContent: 'center', boxShadow: stop.shape === 'bor' ? `0 0 0 4px ${withAlpha(p.mossRgb, 0.16)}` : undefined }}>
              <Text style={{ fontSize: 10, fontWeight: '600', color: stop.shape === 'pub' ? p.onAccent : stop.shape === 'bor' ? p.mossInk : p.ink3 }}>{stop.number}</Text>
            </View>
          </View>
        ))}
      </View>
      <View style={{ flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center' }}>
        <Text style={{ fontSize: 12, color: p.ink3 }}>{season.published}</Text>
        {season.outlineId ? (
          <Pressable accessibilityRole="button" onPress={() => onOutline(season.outlineId ?? '')} testID="open-outline">
            <Text style={{ fontSize: 12, color: p.moss, textDecorationLine: 'underline' }}>{copy.openOutline}</Text>
          </Pressable>
        ) : null}
      </View>
      {season.week || season.pace ? (
        <View style={{ marginTop: 10, borderTopWidth: 1, borderTopColor: p.line }}>
          {season.week ? <Figure label={copy.week} value={season.week} /> : null}
          {season.pace ? <Figure label={copy.pace} value={season.pace} /> : null}
        </View>
      ) : null}
    </View>
  );
}

/** «La obra · bloque 3 de 5» of a work that comes out together: a bar and how much of it is approved (LibreDonde). */
function Whole({ season }: { season: NonNullable<WhereModel['season']> }) {
  const p = usePalette();
  return (
    <View testID="where-whole">
      <Sec more={season.meta ?? undefined}>{season.heading}</Sec>
      <View style={{ backgroundColor: p.raised, borderRadius: 12, paddingVertical: 12, paddingHorizontal: 16, gap: 8 }}>
        <View accessible accessibilityRole="progressbar" accessibilityLabel={season.progressLabel} accessibilityValue={{ min: 0, max: season.total, now: season.value }} style={{ height: 5, borderRadius: 3, backgroundColor: p.line, overflow: 'hidden' }}>
          <View style={{ width: `${season.total ? (season.value / season.total) * 100 : 0}%`, height: 5, backgroundColor: p.ink }} />
        </View>
        <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{season.tally}</Text>
      </View>
    </View>
  );
}

function Figure({ label, value }: { label: string; value: string }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 12, paddingVertical: 7, borderBottomWidth: 1, borderBottomColor: p.line }}>
      <Text style={{ width: 120, fontSize: 12, lineHeight: 17, color: p.ink3 }}>{label}</Text>
      <Text style={{ flex: 1, fontSize: 12, lineHeight: 17, color: p.ink }}>{value}</Text>
    </View>
  );
}

function Strip({ plan }: { plan: NonNullable<WhereModel['plan']> }) {
  const p = usePalette();
  const wide = useWide();
  const days = wide ? plan.days : plan.days.slice(0, 7);
  return (
    <View accessibilityRole="list" testID="where-strip" style={{ flexDirection: 'row', gap: 4, padding: wide ? 0 : 10, paddingHorizontal: wide ? 0 : 12, marginTop: wide ? 12 : 0 }}>
      {days.map((day) => {
        const today = day.state === 'hoy';
        return (
          <View key={day.key} accessible accessibilityLabel={day.title} style={{ flex: 1, alignItems: 'center', gap: 3, paddingTop: 6, paddingBottom: wide ? 8 : 6, borderRadius: 8, backgroundColor: today ? p.mossTint : 'transparent' }}>
            <Text style={{ fontSize: 10, color: p.ink3 }}>{day.letter}</Text>
            <Text style={{ fontSize: wide ? 12 : 13, fontWeight: today ? '600' : '500', color: today ? p.mossInk : p.ink2, fontVariant: ['tabular-nums'] }}>{day.day}</Text>
            <View style={{ width: 10, height: 10, borderRadius: 5, borderWidth: today ? 2 : 1.5, borderColor: day.state === 'pub' || today ? p.moss : p.ink4, borderStyle: day.state === 'skip' ? 'dashed' : 'solid', backgroundColor: day.state === 'pub' ? p.moss : 'transparent' }} />
          </View>
        );
      })}
    </View>
  );
}

function Since({ since }: { since: NonNullable<WhereModel['since']> }) {
  const p = usePalette();
  return (
    <View testID="where-since" style={{ flex: 1.15, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>
        {since.heading} <Text style={{ fontSize: 12, fontWeight: '400', color: p.ink3 }}>{copy.sinceMeta}</Text>
      </Text>
      <View style={{ marginTop: 10 }}>
        <View style={{ position: 'absolute', left: 44, top: 6, bottom: 6, width: 2, backgroundColor: p.line }} />
        {since.lines.map((line, at) => (
          <View key={at} style={{ flexDirection: 'row', gap: 8, alignItems: 'flex-start', paddingVertical: 5 }}>
            <Text style={{ width: 36, textAlign: 'right', fontSize: 11, lineHeight: 19, color: p.ink3 }}>{line.date}</Text>
            <View style={{ width: 16, alignItems: 'center', paddingTop: 4 }}>
              <View style={{ width: line.mark === 'closed' ? 12 : 10, height: line.mark === 'closed' ? 12 : 10, borderRadius: 6, backgroundColor: line.mark === 'closed' ? p.raised : line.mark === 'decided' ? p.hilo[1] : p.moss, borderWidth: line.mark === 'closed' ? 2.5 : 0, borderColor: p.moss, boxShadow: `0 0 0 3px ${p.raised}` }} />
            </View>
            <View style={{ flex: 1 }}>
              <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink3 }}>
                <Text style={{ fontWeight: '600', color: p.ink }}>{line.title}</Text>
                {line.meta ? ` · ${line.meta}` : ''}
              </Text>
              {line.each.map((said, index) => (
                <Text key={index} style={{ fontSize: 13, lineHeight: 19, color: p.ink }}>
                  {said}
                </Text>
              ))}
            </View>
          </View>
        ))}
      </View>
    </View>
  );
}

interface PendingRow {
  readonly key: string;
  readonly icon: string;
  readonly title: string;
  readonly line: string;
  readonly short: string;
  readonly count: number | null;
  readonly onPress?: () => void;
}

/** What is named before the part that explains it, as Descubrimientos finds it. */
function earlyRows(early: readonly EarlyName[], open: (part: string) => void): PendingRow[] {
  const [first] = early;
  if (!first) return [];
  return [{ key: 'early', icon: 'lightbulb', title: discoveries.early, line: first.whole, short: String(early.length), count: early.length, onPress: () => open(first.part) }];
}

function pendingRows(model: WhereModel, early: readonly PendingRow[], onDecisions: () => void, onPractice: () => void): PendingRow[] {
  const { decisions, threads, practice } = model.pending;
  return [
    ...(decisions ? [{ key: 'decisions', icon: 'flag', title: decisions.title, line: decisions.line, short: String(decisions.count), count: decisions.count, onPress: onDecisions }] : []),
    ...early,
    // Its root is a page of Raíces, which is not drawn yet: the row says what is open and waits.
    ...(threads ? [{ key: 'threads', icon: 'git-branch', title: threads.title, line: threads.line, short: String(threads.count), count: threads.count }] : []),
    ...(practice ? [{ key: 'practice', icon: 'target', title: practice.title, line: practice.line, short: practice.short, count: null, onPress: onPractice }] : []),
  ];
}

export function Donde({ model, early = [], onWrite, onOutline, onDecisions, onPractice }: DondeProps) {
  const p = usePalette();
  const wide = useWide();
  const rows = pendingRows(model, earlyRows(early, onWrite), onDecisions, onPractice);
  // A work that comes out together is one column on the tablet too, as iPadLibreDonde draws it.
  if (!wide || model.together) {
    const column = (
      <View testID="donde" style={wide ? { width: '100%', maxWidth: 660, alignSelf: 'center' } : undefined}>
        <DocHead icon="map-pin">{`${es.documentPage.eyebrow.whereWeAre}`}</DocHead>
        <H1>{model.headingShort}</H1>
        {model.today ? <Next model={model.today} onWrite={onWrite} /> : null}
        {model.together && model.season ? <Whole season={model.season} /> : null}
        {model.plan ? (
          <>
            <Sec more={model.plan.bufferShort}>{model.plan.heading}</Sec>
            <View style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
              <Strip plan={model.plan} />
            </View>
          </>
        ) : null}
        {rows.length ? (
          <>
            <Sec>{copy.pending}</Sec>
            <View testID="where-pending" style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
              {rows.map((row, at) => (
                <Pressable key={row.key} accessibilityRole={row.onPress ? 'button' : undefined} disabled={!row.onPress} onPress={row.onPress} testID={`pending-${row.key}`} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
                  {at > 0 ? <View style={{ position: 'absolute', top: 0, left: 52, right: 0, height: 1, backgroundColor: p.line }} /> : null}
                  <Icon name={row.icon} size={22} color={p.moss} />
                  <Text style={{ flex: 1, fontSize: 17, lineHeight: 22, color: p.ink }}>{row.title}</Text>
                  <Text style={{ fontSize: 15, color: p.ink3 }}>{row.short}</Text>
                  {row.onPress ? <Icon name="chevron-right" size={16} color={p.ink4} /> : null}
                </Pressable>
              ))}
            </View>
          </>
        ) : null}
        {model.note ? <Foot>{`«${model.note.text}» ${model.note.when}`}</Foot> : null}
        <Notes notes={model.notes} />
      </View>
    );
    return wide ? <Wrap max={700}>{column}</Wrap> : column;
  }
  return (
    <Wrap max={1040}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
        <Icon name="map-pin" size={14} color={p.moss} />
        <Text style={{ fontSize: 13, color: p.ink3 }}>{es.documentPage.eyebrow.whereWeAre}</Text>
        <Text style={{ marginLeft: 'auto', fontSize: 13, color: p.ink3 }}>{model.lastClose}</Text>
      </View>
      <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(32)} style={[prose(true, 32), { marginTop: 2, fontSize: 32, lineHeight: 40, color: p.ink }]}>{model.heading}</Text>
      {model.today || model.season ? (
        <View style={{ marginTop: 14, flexDirection: 'row', gap: 16, alignItems: 'stretch' }}>
          {model.today ? <Next model={model.today} onWrite={onWrite} /> : null}
          {model.season ? <Season season={model.season} onOutline={onOutline} /> : null}
        </View>
      ) : null}
      {model.plan ? (
        <View testID="where-plan" style={{ marginTop: 16, padding: 16, paddingHorizontal: 18, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
            <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink }}>{model.plan.heading}</Text>
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, height: 24, paddingHorizontal: 10, borderRadius: 12, backgroundColor: p.hiloBg[1] }}>
              <Icon name="hourglass" size={12} color={p.hilo[1]} />
              <Text style={{ fontSize: 12, fontWeight: '500', color: p.hilo[1] }}>{model.plan.buffer}</Text>
            </View>
            <View style={{ marginLeft: 'auto', flexDirection: 'row', gap: 14 }}>
              <Text style={{ fontSize: 12, color: p.ink3 }}>{`● ${model.plan.legend.published}`}</Text>
              <Text style={{ fontSize: 12, color: p.ink3 }}>{`○ ${model.plan.legend.planned}`}</Text>
            </View>
          </View>
          <Strip plan={model.plan} />
        </View>
      ) : null}
      {model.since || rows.length || model.note ? (
        <View style={{ marginTop: 16, flexDirection: 'row', gap: 16, alignItems: 'flex-start' }}>
          {model.since ? <Since since={model.since} /> : null}
          <View style={{ flex: 1, gap: 8 }}>
            {rows.map((row) => (
              <Pressable key={row.key} accessibilityRole={row.onPress ? 'button' : undefined} disabled={!row.onPress} onPress={row.onPress} testID={`pending-${row.key}`} style={{ flexDirection: 'row', gap: 12, alignItems: 'flex-start', padding: 12, paddingHorizontal: 14, borderRadius: 10, backgroundColor: p.panel }}>
                <View style={{ marginTop: 2 }}>
                  <Icon name={row.icon} size={16} color={p.ink3} />
                </View>
                <View style={{ flex: 1 }}>
                  <Text style={{ fontSize: 13, lineHeight: 19, fontWeight: '600', color: p.ink }}>{row.title}</Text>
                  <Text style={{ fontSize: 12, lineHeight: 17, color: p.ink2 }}>{row.line}</Text>
                </View>
                {row.count !== null ? <Text style={{ alignSelf: 'center', fontSize: 12, color: p.ink3 }}>{row.count}</Text> : null}
              </Pressable>
            ))}
            {model.note ? (
              <Text style={[prose(false), { padding: 12, paddingHorizontal: 14, borderRadius: 10, borderWidth: 1, borderStyle: 'dashed', borderColor: p.line2, fontSize: 14, lineHeight: 21, color: p.ink2 }]}>
                {`«${model.note.text}» `}
                <Text style={{ fontFamily: undefined, fontSize: 12, color: p.ink3 }}>{model.note.when}</Text>
              </Text>
            ) : null}
          </View>
        </View>
      ) : null}
      <Notes notes={model.notes} />
    </Wrap>
  );
}
