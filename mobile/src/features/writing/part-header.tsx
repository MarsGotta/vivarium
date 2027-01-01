// Over the text: the header image, the part's name and meta line, what asks for her (a save that failed, two texts to choose between, a
// part that is locked), the folded Preparar line and the draft.
import { useMemo, useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { es, agree, fill } from '@ui/copy/es';
import { notes } from '@ui/copy/notes';
import { outsideBody, outsideTitle } from '@ui/rules/phrases';
import { castLine, firstSentences, planExcerpt, practiceLine } from '@ui/rules/documents/preparation';
import type { TypeInfo } from '@engine/bindings';

import { sync as syncWords, write } from '../../copy/copy';
import { type Part } from '../../space/part';
import { usePalette } from '../../theme/palette';
import { Btn, Card } from '../../ui/kit';
import { conflictOf } from '../phone/sync';
import { useSync } from '../phone/use-sync';
import { ReadingLine } from '../review/second-reading';
import { PrepareScene } from '../story/discoveries/prepare-scene';
import { HeaderImage } from './cover';
import { DraftBlock } from './draft';
import { metaParts, prepareLine } from './part';
import type { Theirs } from './part-session';
import type { PartDesk } from './use-part-actions';
import { WriteCloud } from './write-cloud';
import { LockLine, MetaLine, NotSavedLine, PartTitle, PrepareLine, type PrepareCard } from './write-parts';

export interface PartHeaderProps extends PartDesk {
  readonly wide: boolean;
  /** While she types, the keyboard leaves the text the little room there is. */
  readonly typing: boolean;
  /** What a screenshot's launch opens of the header image. */
  readonly opensImage: 'actions' | 'describe' | undefined;
}

export function PartHeader({ wide, ...of }: PartHeaderProps) {
  const { part } = of.screen;
  if (!part) return null;
  return (
    <View style={{ paddingHorizontal: wide ? 0 : 16 }}>
      <Heading part={part} {...of} />
      <Asking part={part} {...of} />
      <Under part={part} {...of} />
    </View>
  );
}

type Of = Omit<PartHeaderProps, 'wide'> & { readonly part: Part };

/** The header image, the name and the meta line. */
function Heading({ part, screen, review, typing, opensImage }: Of) {
  const { node, label, frozen, session, hold } = screen;
  const current = session.saver.current;
  const minutes = current?.readingMinutes ?? part.readingMinutes ?? 1;
  return (
    <>
      {typing && !review.cover.open ? null : <HeaderImage key={hold} cover={review.cover} frozen={frozen} opens={opensImage} />}
      <PartTitle>{label}</PartTitle>
      <MetaLine {...metaParts({ part, minutes, planned: node?.planned ?? null, number: node?.numberText ?? null })} save={current?.state ?? 'saved'} saving={current?.saving ?? false} />
    </>
  );
}

/** What asks for her before she goes on. */
function Asking({ part, screen, review, actions }: Of) {
  const { session, work, partId, node, hold } = screen;
  const p = usePalette();
  const sync = useSync();
  const current = session.saver.current;
  return (
    <>
      {current?.refusal === 'failed' ? <NotSavedLine retry={() => void current.flush()} /> : null}
      {conflictOf(sync.state, work, partId) ? (
        <Pressable testID="sync-mark" accessibilityRole="button" onPress={sync.openSheet} style={{ alignSelf: 'flex-start', paddingVertical: 4, flexDirection: 'row', alignItems: 'center', gap: 6 }}>
          {/* The warning colour is for a dot: as text it does not reach 4.5:1 on the light paper. */}
          <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: p.warn }} />
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{syncWords.mark}</Text>
        </Pressable>
      ) : null}
      {session.theirs ? <OutsideNotice part={part} theirs={session.theirs} onFollow={session.follow} onKeep={session.keepMine} /> : null}
      <WriteCloud versions={review.twoVersions} part={hold} noun={node?.level?.noun ?? ''} gender={part.gender} />
      {part.locked ? <LockLine key={partId} status={part.status} unlock={actions.unlock} /> : null}
    </>
  );
}

/** The second reading, the Preparar line and the draft. */
function Under({ part, screen, review, typing }: Of) {
  const { work, nodes, view } = screen;
  const plans = view?.types.some((kind) => kind.holdsPlan) ?? true;
  const card = useMemo(() => prepareCard(part, nodes, work, plans), [part, nodes, work, plans]);
  return (
    <>
      <ReadingLine ctl={review.second} />
      {card && !typing ? <PrepareLine card={card} /> : null}
      <DraftBlock draft={review.draft} />
    </>
  );
}

/** The folded Preparar line of the desktop's rules, and the three lines it unfolds to. */
function prepareCard(part: Part, nodes: Parameters<typeof prepareLine>[1], work: string, plans: boolean): PrepareCard | null {
  const folded = prepareLine(part, nodes, plans);
  const context = part.preparation;
  if (folded === null || !context) return null;
  const catalogue = part.catalogue ?? undefined;
  const plan = firstSentences(planExcerpt(context.plan, [], context.part_item), 2);
  const after = [
    castLine(context.roots, catalogue),
    (() => {
      const practice = practiceLine(context.practice_now, context.practice);
      return practice ? fill(es.prepare.practiceLine, { practice }) : '';
    })(),
  ].filter(Boolean);
  return { folded, lines: plan ? [plan] : [], after, more: <PrepareScene work={work} part={part.id} names={context.roots} catalogue={catalogue} /> };
}

/** The desktop's question when a file changed outside Vivarium: both texts are in a version (the practice guide has none), and she picks
 * with which to go on. Of a file that is not there it says so, and she can have it back with what she wrote. `onKeep` answers whether
 * it could be. */
function OutsideNotice({ part, theirs, onFollow, onKeep }: { part: Part; theirs: Theirs; onFollow: () => void; onKeep: () => boolean }) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  const gone = theirs === 'gone';
  const body = gone ? (failed ? write.notBack : notes.failed) : outsideBody({ gender: part.gender } as TypeInfo, theirs.modifiedAt, theirs.kept);
  return (
    <Card wash testID="write-outside" style={{ marginBottom: 14 }}>
      <Text accessibilityRole="header" style={{ fontSize: 16, lineHeight: 21, fontWeight: '600', color: p.ink }}>
        {gone ? fill(es.outsideFiles.missing, { name: part.label }) : outsideTitle(part.label)}
      </Text>
      <Text accessibilityLiveRegion="polite" style={{ marginTop: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{body}</Text>
      <View style={{ flexDirection: 'row', gap: 8, marginTop: 12 }}>
        {gone ? (
          <Btn small label={agree(es.outsideFiles.recover, part.gender)} onPress={() => setFailed(!onKeep())} testID="recover-part" />
        ) : (
          <>
            <Btn small label={es.outside.keepMine} onPress={onKeep} testID="keep-mine" />
            <Btn small variant="secondary" label={es.outside.followOutside} onPress={onFollow} testID="follow-outside" />
          </>
        )}
      </View>
    </Card>
  );
}
