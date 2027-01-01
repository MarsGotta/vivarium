// The notice of what changed outside (iPhoneCambiosFuera, and on the iPad the desktop's CambiosFuera), over the foot of the screen
// (`ui/foot.tsx`). On the iPhone each file opens with a tap, and the notice goes with × or when she opens another place. The iPad's
// is the desktop's: what changed under each line, the way back, and a line at the foot once closed without looking.
import { router, useGlobalSearchParams, useSegments } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import { es, fill } from '@ui/copy/es';
import type { OutsidePassage } from '@engine/bindings';

import { lineWords, manyWords, oneWords, rowButton, stateWord, type OutsideRow } from '@ui/rules/writing/outside-files';
import { openPart, openRoot } from '../../space/routes';
import { useSpace } from '../../space/space-context';
import { useArrivals, type Arrivals } from './use-arrivals';
import { arrived } from '../../copy/copy';
import { shellFor } from '../../platform/layout';
import { openTreePage } from '../tree/TreePages';
import { FootName, FootNotice, FootRow, useRaised } from '../../ui/foot';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Passages } from '../review/second-reading';

const copy = es.outsideFiles;
/** The most rows the notice shows before its list scrolls, so that it never covers the text. */
const ROWS_HEIGHT = 4 * 46;

/** Opens the place a row is about, when it has one on this device. */
function openRow(work: string, row: OutsideRow, pages: ReturnType<typeof useSpace>['reading']): void {
  if (row.place === 'root') return openRoot(work, row.id);
  const document = pages?.views[work]?.documents.find((one) => one.id === row.id);
  if (document) return openTreePage(work, document.kind as Parameters<typeof openTreePage>[1]);
  if (row.place === 'entry') return router.navigate('/cuaderno');
  openPart(work, row.id);
}

function Small({ label, onPress, testID, said }: { label: string; onPress: () => void; testID: string; said?: string }) {
  const p = usePalette();
  return (
    <Pressable testID={testID} accessibilityRole="button" accessibilityLabel={said ?? label} onPress={onPress} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 8 }}>
      <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{label}</Text>
    </Pressable>
  );
}

interface RowProps {
  readonly row: OutsideRow;
  readonly wide: boolean;
  readonly single: boolean;
  readonly arrivals: Arrivals;
  readonly onOpen: () => void;
}

function Line({ row, wide, single, arrivals, onOpen }: RowProps) {
  const p = usePalette();
  const [passages, setPassages] = useState<readonly OutsidePassage[] | 'unread' | null>(null);
  const [failed, setFailed] = useState(false);
  const openable = row.change !== 'missing';
  const takeBack = () => setFailed(!arrivals.takeBack(row.id));
  const name = { icon: row.icon, name: row.full, state: stateWord(row) };
  if (!wide) return <FootRow {...name} testID={`arrived-${row.id}`} onPress={openable ? onOpen : undefined} />;
  const changed = row.change === 'changed';
  const word = changed && single ? (passages === null ? copy.seeChanges : copy.hide) : rowButton(row, passages !== null, !single);
  const press = () => {
    if (row.change === 'new') return onOpen();
    setPassages(passages !== null ? null : changed ? arrivals.passages(row.id) : []);
  };
  const back = row.change === 'missing' ? copy.recover[row.gender] : copy.takeBack;
  return (
    <View style={{ borderTopWidth: 1, borderTopColor: p.line, paddingHorizontal: 12 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, minHeight: 46 }}>
        <FootName {...name} />
        <Small testID={`arrived-${row.id}`} label={word} said={`${word}: ${row.full}`} onPress={press} />
      </View>
      {passages !== null ? (
        <View testID={`arrived-changes-${row.id}`} style={{ paddingBottom: 8 }}>
          {changed ? <Passages passages={passages === 'unread' ? 'none' : passages} none={passages === 'unread' ? copy.unread : copy.noPassages} /> : null}
          {changed || row.change === 'missing' ? (
            <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
              <Small testID={`arrived-back-${row.id}`} label={back} onPress={takeBack} />
              <Small testID={`arrived-open-${row.id}`} label={copy.open} onPress={onOpen} />
            </View>
          ) : null}
          {failed ? <Text style={{ fontSize: 13, color: p.warn }}>{copy.failed}</Text> : null}
        </View>
      ) : null}
    </View>
  );
}

export function ArrivalNotice() {
  const p = usePalette();
  const raised = useRaised();
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const { reading, current } = useSpace();
  const arrivals = useArrivals();
  const { notice, round, rows, close } = arrivals;
  /** Closed without looking, on the iPad: a line at the foot recalls it. */
  const [folded, setFolded] = useState(false);
  const looked = useRef(false);
  const segments = useSegments();
  const params = useGlobalSearchParams<{ part?: string; root?: string; doc?: string }>();
  const place = [current?.id, segments[segments.length - 1], params.part, params.root, params.doc].join('|');
  const shownAt = useRef<string | null>(null);

  useEffect(() => {
    setFolded(false);
    looked.current = false;
    shownAt.current = null;
  }, [round]);
  // The iPhone's notice stays until she closes it or opens another place.
  useEffect(() => {
    if (!notice || wide) return;
    if (shownAt.current === null) shownAt.current = place;
    else if (shownAt.current !== place) close();
  }, [notice, wide, place, close]);

  if (!notice || !current || rows.length === 0) return null;
  if (folded) {
    return (
      <Pressable
        testID="arrivals-line"
        accessibilityRole="button"
        accessibilityLabel={lineWords(rows.length)}
        onPress={() => {
          looked.current = true;
          setFolded(false);
        }}
        style={[{ alignSelf: 'flex-start', minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6, paddingHorizontal: 14 }, raised]}
      >
        <Icon name="history" size={16} color={p.ink3} />
        <Text style={{ fontSize: 14, color: p.ink2 }}>{lineWords(rows.length)}</Text>
      </Pressable>
    );
  }
  const now = Math.floor(Date.now() / 1000);
  const single = rows.length === 1;
  // The iPhone's notice only says they are up to date, as drawn: what the version of before serves for is done on the wide screen.
  const told = wide ? notice : { ...notice, kept: false };
  const words = single ? oneWords(rows[0] as OutsideRow, told, now, params.part === rows[0]?.id) : manyWords(rows, told, now);
  const title = wide || single ? words.title : fill(arrived.many, { count: String(rows.length) });
  const dismiss = () => (wide && !looked.current ? setFolded(true) : close());
  return (
    <FootNotice testID="arrivals" region={copy.region} title={title} body={words.body} close={copy.close} onClose={dismiss}>
      <ScrollView style={{ maxHeight: wide ? 2.5 * ROWS_HEIGHT : ROWS_HEIGHT }} bounces={false}>
        {rows.map((row) => (
          <Line
            key={row.id}
            row={row}
            wide={wide}
            single={single}
            arrivals={{ ...arrivals, passages: (id) => ((looked.current = true), arrivals.passages(id)) }}
            onOpen={() => {
              looked.current = true;
              openRow(current.id, row, reading);
            }}
          />
        ))}
      </ScrollView>
    </FootNotice>
  );
}
