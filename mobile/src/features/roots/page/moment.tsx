// «Poner una fecha» (MovilLibre, E162): a text of the work, a day, a month, a year or an era, or a span. What is written is read
// by the engine and said before it is kept: nothing is saved until «Guardar».
import { datesCopy } from '@ui/copy/dates';
import { es, fill } from '@ui/copy/es';
import { branchChoices, referenceTo, resolvePath } from '@ui/rules/roots/properties';
import { capitalize } from '@ui/rules/phrases';
import { momentWords } from '@ui/rules/story/seasons';
import { understoodLine } from '@ui/rules/roots/understood';
import type { PropertyValueView, Understanding } from '@engine/bindings';
import { useState } from 'react';
import { Text, View } from 'react-native';

import { useLaunchStep } from '../../../platform/launch-step';
import { dating as copy } from '../../../copy/copy';
import { attempt } from '../../../space/roots-reads';
import { usePalette } from '../../../theme/palette';
import { Box } from '../../../ui/field';
import { Btn, Eyebrow, Foot, Group, Row } from '../../../ui/kit';
import { readMoment } from './bridge';
import type { EditorProps } from './editors-plain';
import { usePagesSpace, type OpenRoot } from './use-root';

type Way = 'part' | 'day' | 'month' | 'year' | 'span';
const WAYS: readonly Way[] = ['part', 'day', 'month', 'year', 'span'];

/** The words a span is written with, as the engine reads them back: «de febrero a abril». */
export const spanWords = (from: string, to: string): string => (from.trim() && to.trim() ? fill(copy.spanWritten, { from: from.trim(), to: to.trim() }) : '');

/** The line under what is written: a span of months of no year says it comes back each year; anything else as the Mac says it. */
export function datedLine(name: string, said: Understanding | null): string | null {
  if (said?.kind === 'date' && said.from.year === null && said.from.day === null && said.to.day === null && said.from.month !== said.to.month) {
    const month = (at: number | null) => (at === null ? '' : (datesCopy.months[at - 1] ?? ''));
    return fill(copy.everyYear, { name, from: month(said.from.month), to: month(said.to.month) });
  }
  return understoodLine(said);
}

/** What the words say, read as the desktop reads them. */
function useSaid(open: OpenRoot, words: string): Understanding | null {
  const space = usePagesSpace();
  if (!space || !words.trim()) return null;
  return attempt(() => readMoment(space, open.work, words)) ?? null;
}


/** The field or the months of the way chosen. */
function Entry({ way, draft, write, span, writeSpan }: { way: Way; draft: string; write: (words: string) => void; span: readonly [string, string]; writeSpan: (span: [string, string]) => void }) {
  if (way === 'month') {
    return (
      <Group testID="moment-months">
        {datesCopy.months.map((month) => (
          <Row key={month} title={capitalize(month)} current={draft === month} meta={draft === month ? '✓' : undefined} onPress={() => write(month)} testID={`month-${month}`} />
        ))}
      </Group>
    );
  }
  if (way === 'span') {
    return (
      <View style={{ gap: 6 }}>
        <Box testID="moment-from" accessibilityLabel={copy.since} placeholder={copy.since} value={span[0]} onChangeText={(words) => writeSpan([words, span[1]])} autoCapitalize="none" />
        <Box testID="moment-to" accessibilityLabel={copy.until} placeholder={copy.until} value={span[1]} onChangeText={(words) => writeSpan([span[0], words])} autoCapitalize="none" />
      </View>
    );
  }
  return <Box testID="moment-text" accessibilityLabel={way === 'day' ? copy.ways.day : copy.ways.year} value={draft} onChangeText={write} autoCapitalize="none" autoFocus />;
}

/** The texts of the work, to say the moment by one of them. */
function Parts({ open, chosen, say }: { open: OpenRoot; chosen: string | null; say: EditorProps['say'] }) {
  return (
    <Group testID="moment-parts">
      {branchChoices(open.nodes, null).slice(0, 8).map((node) => (
        <Row key={node.id} title={node.code} meta={chosen === node.id ? '✓' : undefined} current={chosen === node.id} onPress={() => say([referenceTo(open.root, node.id)])} testID={`moment-${node.id}`} />
      ))}
    </Group>
  );
}

export function MomentEditor({ open, value, say, label }: EditorProps & { open: OpenRoot; value: PropertyValueView }) {
  const p = usePalette();
  const written = value.words[0] ?? '';
  const branch = open.nodes.find((node) => node.id === resolvePath(open.root, written));
  const kept = branch ? '' : written;
  // A date written in figures is shown in words; what she wrote stays until she saves something else.
  const inWords = momentWords(kept);
  const [way, setWay] = useState<Way | null>(branch ? 'part' : null);
  const [draft, setDraft] = useState(inWords);
  const [span, setSpan] = useState<[string, string]>(['', '']);
  useLaunchStep('moment', (asked) => {
    const [name, first = '', second = ''] = asked.split('/');
    setWay(name as Way);
    if (name === 'span') setSpan([first, second]);
    else setDraft(first);
  });
  const words = way === 'span' ? spanWords(span[0], span[1]) : draft.trim();
  const shown = way === null || way === 'part' ? kept : words;
  const line = datedLine(label, useSaid(open, shown));
  const choose = (next: Way) => {
    setWay(next === way ? null : next);
    setDraft(next === 'month' ? '' : inWords);
  };
  return (
    <View style={{ gap: 6 }}>
      <Eyebrow>{copy.title}</Eyebrow>
      <Group testID="moment-ways">
        {WAYS.map((each) => (
          <Row key={each} title={copy.ways[each]} current={way === each} chevron={way === each ? 'down' : 'right'} onPress={() => choose(each)} testID={`way-${each}`} />
        ))}
        <Row title={es.rootPage.properties.notKnown} current={written === ''} onPress={() => say([''])} testID="moment-unknown" />
      </Group>
      {way === 'part' ? <Parts open={open} chosen={branch?.id ?? null} say={say} /> : null}
      {way && way !== 'part' ? <Entry way={way} draft={draft} write={setDraft} span={span} writeSpan={setSpan} /> : null}
      {line ? <Text testID="understood" style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{line}</Text> : null}
      {way && way !== 'part' ? <Btn small label={copy.save} disabled={!words || words === kept || words === inWords} onPress={() => say([words])} testID="moment-save" style={{ alignSelf: 'flex-start' }} /> : null}
      <Foot>{copy.hint}</Foot>
    </View>
  );
}
