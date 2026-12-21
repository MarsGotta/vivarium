// P10 «Comprobar antes de publicar»: the three steps of the board. The first needs no model and runs here: the norm's slips (fixed all
// at once or one by one, each showing the exact words that will be written), the names that look like a root's and the warnings of the
// story's scenes. The second and third ask a model, so they are drawn and wait for the AI through the Mac. Under them the part's
// craft, and «Marcar como publicada», which nothing here blocks.
import { Pressable, Text, View } from 'react-native';
import { es, fill } from '@ui/copy/es';
import type { NormKind } from '@engine/bindings';

import { changeLine, craftRows, fixAllLabel, stepLine, summaryLine, warningLines, type PublishModel } from '../model/check';
import { misspeltRows, type SpellingState } from '../model/spelling';
import { ai as aiWords, review as words } from '../model/copy';
import { usePalette } from '../theme/palette';
import { Group, Sec, Foot } from '../ui/kit';
import { Icon } from '../ui/Icon';
import { Pill, type AskTheMac } from './comments';
import { useRing } from './frame';
import type { CheckController } from './use-review';

/** `.vm-step`: a numbered step of the check; the first is done in moss, a step that waits is plain. */
function Step({ n, state, title, children, first }: { n: number; state: 'ok' | 'wait' | 'ready'; title: string; children: React.ReactNode; first?: boolean }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 12, paddingVertical: 12, paddingHorizontal: 16, borderTopWidth: first ? 0 : 1, borderTopColor: p.line }}>
      <View style={{ width: 26, height: 26, borderRadius: 13, alignItems: 'center', justifyContent: 'center', backgroundColor: state === 'ok' ? p.moss : p.sunk }}>
        {state === 'ok' ? <Icon name="check" size={15} color={p.onAccent} /> : <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink2 }}>{String(n)}</Text>}
      </View>
      <View style={{ flex: 1, opacity: state === 'wait' ? 0.6 : 1 }}>
        <Text style={{ fontSize: 16, fontWeight: '600', color: p.ink }}>{title}</Text>
        {children}
      </View>
    </View>
  );
}

function Small({ children }: { children: React.ReactNode }) {
  const p = usePalette();
  return <Text style={{ marginTop: 2, fontSize: 14, lineHeight: 20, color: p.ink2 }}>{children}</Text>;
}

/** The words the spelling check marks: each once, with how many times, and the way to the first of its marks, where its menu opens. */
const SHOWN = 8;
function Misspelt({ spelling, onGoTo }: { spelling: SpellingState; onGoTo: (index: number) => void }) {
  const p = usePalette();
  const rows = misspeltRows(spelling.words);
  if (rows.length === 0) return null;
  const more = rows.length - SHOWN;
  return (
    <View testID="misspelt" style={{ marginTop: 10, borderRadius: 10, backgroundColor: p.mossWash, paddingHorizontal: 12 }}>
      {rows.slice(0, SHOWN).map((row, index) => (
        <View
          key={row.word}
          testID={`misspelt-${row.word}`}
          style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 8, borderTopWidth: index === 0 ? 0 : 1, borderTopColor: p.line }}
        >
          <Text numberOfLines={1} style={{ flexShrink: 1, fontSize: 15, lineHeight: 20, fontWeight: '600', color: p.ink }}>
            {`«${row.word}»`}
            {row.times > 1 ? <Text style={{ fontWeight: '400', color: p.ink3 }}>{` ×${row.times}`}</Text> : null}
          </Text>
          <View style={{ marginLeft: 'auto' }}>
            <Pill label={es.norm.goToSpelling} variant="quiet" onPress={() => onGoTo(row.index)} testID={`go-misspelt-${row.word}`} />
          </View>
        </View>
      ))}
      {more > 0 ? (
        <Text style={{ paddingVertical: 10, fontSize: 13, color: p.ink3 }}>{more === 1 ? 'y una falta más' : `y ${more} faltas más`}</Text>
      ) : null}
    </View>
  );
}

/** What the first step says and offers. */
function FirstStep({ ctl, spelling, onGoToSpelling, onOpenRoot }: { ctl: CheckController; spelling: SpellingState; onGoToSpelling: (index: number) => void; onOpenRoot: (id: string) => void }) {
  const p = usePalette();
  const report = ctl.report;
  if (!report) {
    return <Small>{ctl.busy ? words.check.checking : ctl.trouble ? words.check.unsaved : words.check.checking}</Small>;
  }
  const slips = ctl.stale ? [] : report.slips;
  const total = slips.length;
  return (
    <>
      <Small>{ctl.stale ? es.norm.stale : summaryLine({ spelling: typeof spelling.count === 'number' ? spelling.count : null, slips, names: ctl.names })}</Small>
      <Misspelt spelling={spelling} onGoTo={onGoToSpelling} />
      {total > 0 && ctl.step === null ? (
        <View style={{ flexDirection: 'row', gap: 6, marginTop: 8 }}>
          <Pill label={total > 1 ? 'Arreglar todo' : fixAllLabel(total)} variant="primary" disabled={ctl.busy} onPress={() => void ctl.fix(null)} testID="fix-all" />
          <Pill label={es.norm.oneByOne} variant="secondary" onPress={() => void ctl.go(0)} testID="one-by-one" />
        </View>
      ) : null}
      {total > 0 && ctl.step !== null ? (
        <View style={{ marginTop: 8, gap: 8 }}>
          <Text testID="step-line" accessibilityLiveRegion="polite" style={{ fontSize: 13, color: p.ink3 }}>
            {stepLine(ctl.step, total)}
          </Text>
          {slips[ctl.step] ? (
            <Text testID="step-change" style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>
              {changeLine(slips[ctl.step]?.kind as NormKind, ctl.change) ?? ''}
            </Text>
          ) : null}
          <View style={{ flexDirection: 'row', gap: 6, flexWrap: 'wrap' }}>
            <Pill label={es.norm.fixThis} variant="primary" disabled={ctl.busy} onPress={() => void ctl.fix(ctl.step)} testID="fix-this" />
            <Pill label={es.norm.previous} variant="secondary" onPress={() => void ctl.go(((ctl.step ?? 0) - 1 + total) % total)} testID="step-previous" />
            <Pill label={es.norm.next} variant="secondary" onPress={() => void ctl.go(((ctl.step ?? 0) + 1) % total)} testID="step-next" />
            <Pill label={es.norm.stepsDone} variant="quiet" onPress={() => void ctl.go(null)} testID="step-done" />
          </View>
        </View>
      ) : null}
      {ctl.names.map((card) => (
        <View key={card.word} testID={`name-${card.word}`} style={{ marginTop: 10, padding: 10, borderRadius: 10, backgroundColor: p.mossWash }}>
          <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
            <Text style={{ fontWeight: '600', color: p.ink }}>{`«${card.word}» `}</Text>
            {es.norm.unknownName.looksLike}
          </Text>
          <View style={{ flexDirection: 'row', gap: 6, marginTop: 8, flexWrap: 'wrap' }}>
            {card.rootId ? <Pill label={fill(es.norm.unknownName.alias, { name: card.rootName ?? card.word })} variant="secondary" onPress={() => ctl.alias(card)} testID={`alias-${card.word}`} /> : null}
            {card.rootId ? <Pill label={card.rootName ?? ''} variant="quiet" onPress={() => onOpenRoot(card.rootId as string)} /> : null}
            <Pill label={es.norm.unknownName.ignore} variant="quiet" onPress={() => ctl.ignore(card)} testID={`ignore-${card.word}`} />
          </View>
        </View>
      ))}
      {ctl.warnings.length > 0 ? (
        <View style={{ marginTop: 10, gap: 6 }}>
          <Text style={{ fontSize: 13, fontWeight: '600', color: p.ink3 }}>{words.check.warnings}</Text>
          {warningLines(ctl.warnings).map((line, index) => (
            <Text key={index} style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
              {line}
            </Text>
          ))}
        </View>
      ) : null}
      {ctl.stale ? (
        <View style={{ marginTop: 8 }}>
          <Pill label={words.check.again} variant="secondary" onPress={() => void ctl.run()} testID="check-again" />
        </View>
      ) : null}
    </>
  );
}

export function CheckBody({
  ctl,
  spelling,
  onGoToSpelling,
  published,
  onMark,
  onOpenRoot,
  onAsk,
}: {
  ctl: CheckController;
  /** What the spelling check marks in the text now. */
  spelling: SpellingState;
  onGoToSpelling: (index: number) => void;
  /** The part is already published: the foot's action opens its close in place of marking it. */
  published: boolean;
  onMark: () => void;
  onOpenRoot: (id: string) => void;
  /** The model's parts ask the Mac's team through the chat. */
  onAsk: AskTheMac;
}) {
  const p = usePalette();
  const ring = useRing();
  const rows = ctl.report ? craftRows(ctl.report.craft, ctl.paragraphs) : [];
  return (
    <View testID="check-body" style={{ flexGrow: 1 }}>
      <Group ring={ring}>
        <Step n={1} state="ok" title={words.check.step1} first>
          <FirstStep ctl={ctl} spelling={spelling} onGoToSpelling={onGoToSpelling} onOpenRoot={onOpenRoot} />
        </Step>
        <Step n={2} state="ready" title={words.check.step2}>
          <Small>{words.check.consistency}</Small>
          <View style={{ marginTop: 8, alignSelf: 'flex-start' }}>
            <Pill label={words.check.ask} variant="secondary" onPress={() => onAsk(aiWords.entry.consistency, 'send')} testID="check-consistency" />
          </View>
        </Step>
        <Step n={3} state="ready" title={words.check.step3}>
          <Small>{words.check.copyedit}</Small>
          <View style={{ marginTop: 8, alignSelf: 'flex-start' }}>
            <Pill label={words.check.ask} variant="secondary" onPress={() => onAsk(aiWords.entry.copyedit, 'send')} testID="check-copyedit" />
          </View>
        </Step>
      </Group>
      {rows.length > 0 ? (
        <>
          <Sec>{words.check.craft}</Sec>
          <Group ring={ring}>
            {rows.map((row) => (
              <View key={row.label} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12 }}>
                <Text style={{ flexShrink: 1, fontSize: 17, lineHeight: 22, color: p.ink }}>{row.label}</Text>
                <Text style={{ marginLeft: 'auto', fontSize: 15, color: p.ink3 }}>{row.value}</Text>
              </View>
            ))}
          </Group>
        </>
      ) : null}
      <Foot>{words.check.nothing}</Foot>
      <View style={{ flexGrow: 1, minHeight: 20 }} />
      <Pressable
        testID="mark-published"
        accessibilityRole="button"
        accessibilityLabel={published ? words.publish.closeCycle : es.norm.mark}
        onPress={onMark}
        style={{ minHeight: 50, borderRadius: 12, backgroundColor: p.ink, alignItems: 'center', justifyContent: 'center' }}
      >
        <Text style={{ fontSize: 17, fontWeight: '600', color: p.paper }}>{published ? words.publish.closeCycle : es.norm.mark}</Text>
      </Pressable>
    </View>
  );
}

/** What marking the part as published tells before it does: Vivarium publishes nothing, and what the marking changes. */
export function PublishBody({ model, busy, trouble, onConfirm, onCancel }: { model: PublishModel; busy: boolean; trouble: string | null; onConfirm: () => void; onCancel: () => void }) {
  const p = usePalette();
  return (
    <View testID="publish-body" style={{ flexGrow: 1 }}>
      <Text accessibilityRole="header" style={{ fontSize: 20, lineHeight: 26, fontWeight: '600', color: p.ink }}>
        {model.title}
      </Text>
      <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.publish.body}</Text>
      <Sec>{es.publish.marking}</Sec>
      <Group>
        {[es.publish.cycleClose, model.facts, model.reading, model.comments]
          .filter((line): line is string => line !== null)
          .map((line) => (
            <View key={line} style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, justifyContent: 'center' }}>
              <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{line}</Text>
            </View>
          ))}
      </Group>
      {trouble ? <Foot>{trouble}</Foot> : null}
      <View style={{ flexGrow: 1, minHeight: 20 }} />
      <View style={{ gap: 8 }}>
        <Pressable
          testID="publish-confirm"
          accessibilityRole="button"
          accessibilityLabel={es.publish.confirm}
          accessibilityState={{ disabled: busy }}
          disabled={busy}
          onPress={onConfirm}
          style={{ minHeight: 50, borderRadius: 12, backgroundColor: p.ink, alignItems: 'center', justifyContent: 'center', opacity: busy ? 0.5 : 1 }}
        >
          <Text style={{ fontSize: 17, fontWeight: '600', color: p.paper }}>{es.publish.confirm}</Text>
        </Pressable>
        <Pressable testID="publish-cancel" accessibilityRole="button" accessibilityLabel={es.publish.cancel} onPress={onCancel} style={{ minHeight: 44, alignItems: 'center', justifyContent: 'center' }}>
          <Text style={{ fontSize: 17, color: p.moss }}>{es.publish.cancel}</Text>
        </Pressable>
      </View>
    </View>
  );
}
