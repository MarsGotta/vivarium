// At the top of the Índice once the work was published and corrected (MovilLibre «Publicada y cambiada después»): which
// texts, what they said then and publishing again.
import { useEffect, useState } from 'react';
import { Text, View } from 'react-native';
import type { BookChange, BookSummary } from '@engine/bindings';
import { bookCopy as copy } from '@ui/copy/book';
import { es, fill } from '@ui/copy/es';
import { secondReadingCopy } from '@ui/copy/second-reading';
import { changedLine } from '@ui/rules/publishing/book';
import { longDate } from '@ui/rules/dates';

import { useSpace } from '../../space/space-context';
import { Passages } from '../review/second-reading';
import { usePalette } from '../../theme/palette';
import { Btn, Card } from '../../ui/kit';
import { PublishWork } from './PublishWork';

function useSince(work: string, open: boolean) {
  const { space, reading } = useSpace();
  const [summary, setSummary] = useState<BookSummary | null>(null);
  useEffect(() => {
    let there = true;
    void (async () => {
      try {
        const next = JSON.parse(await space!.bookSummary(work)) as BookSummary;
        if (there) setSummary(next);
      } catch {
        if (there) setSummary(null);
      }
    })();
    return () => {
      there = false;
    };
    // Read again once the sheet closes: it may have been published once more.
  }, [space, reading, work, open]);
  const changes = async (): Promise<BookChange[]> => {
    try {
      return JSON.parse(await space!.bookChanges(work)) as BookChange[];
    } catch {
      return [];
    }
  };
  return { summary, changes };
}

export function SinceLine({ work }: { work: string }) {
  const p = usePalette();
  const [again, setAgain] = useState(false);
  const [texts, setTexts] = useState<BookChange[] | null>(null);
  const { summary, changes } = useSince(work, again);
  const day = summary?.publishedOn;
  const changed = summary ? changedLine(summary) : null;
  return (
    <>
      {summary && day && changed ? (
        // Over the list, in its own column on the iPad.
        <Card testID="since-published" style={{ marginBottom: 14, gap: 4, width: '100%', maxWidth: 668, alignSelf: 'center' }}>
          <Text style={{ fontSize: 12, fontWeight: '600', color: p.ink2 }}>{fill(copy.marked, { day: longDate(day) })}</Text>
          <Text style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{changed}</Text>
          <Text style={{ fontSize: 15, lineHeight: 20, color: p.ink2 }}>{summary.changed.join(' · ')}</Text>
          {texts?.map((text) => (
            <View key={text.id} style={{ marginTop: 6 }}>
              <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{text.name}</Text>
              <Passages passages={text.passages ?? 'none'} none={es.namedVersion.notKept} />
            </View>
          ))}
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginTop: 8 }}>
            <Btn small variant="secondary" label={texts ? secondReadingCopy.secondReading.hideChanges : copy.seeChanges} onPress={() => (texts ? setTexts(null) : void changes().then(setTexts))} testID="since-see" />
            <Btn small variant="secondary" label={copy.again} onPress={() => (setTexts(null), setAgain(true))} testID="since-again" />
          </View>
        </Card>
      ) : null}
      {again ? <PublishWork work={work} onClose={() => setAgain(false)} /> : null}
    </>
  );
}
