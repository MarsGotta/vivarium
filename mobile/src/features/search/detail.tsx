// The chosen result: its sentence between the one before and the one after, or what became of it (E91, E97). The iPhone's
// sheet and the iPad's column at the right.
import type { ReactNode } from 'react';
import { Text, View } from 'react-native';
import type { SearchResult } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { type FaceWork, contextLine, headOf, saidAs, shortName } from '@ui/rules/search/search-faces';
import type { Verdict } from '@ui/rules/search/search';
import { useWork } from '../../space/use-work';
import { SidePanel } from '../../ui/frame';
import { usePalette } from '../../theme/palette';
import { BoardDetail, TextAction, useWide } from '../../ui/board';
import { Btn, IconButton, prose } from '../../ui/kit';
import { Hits } from './found';

const words = es.search;

export interface DetailProps {
  readonly result: SearchResult;
  readonly asked: string;
  readonly work: FaceWork;
  readonly verdict: Verdict | null;
  readonly onOpen: () => void;
  readonly onRemove: () => void;
  /** The iPhone's sheet and a column drawn over the list have their cross. */
  readonly onClose?: () => void;
}

function SaidNot({ title, body, children }: { title?: string; body: string; children: ReactNode }) {
  const p = usePalette();
  return (
    <View testID="search-said-not" accessibilityLiveRegion="polite">
      {title ? <Text style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{title}</Text> : null}
      <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{body}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 18, marginTop: 4 }}>{children}</View>
    </View>
  );
}

/** «Abrir la parte», in the words of the work's kit. */
function useOpenChanged(result: SearchResult): string {
  const { view } = useWork();
  const place = result.place;
  const node = place.area === 'branches' ? view?.nodes.find((one) => one.id === place.branchId) : undefined;
  return node ? fill(es.calendar.open, { the: es.calendar.the[node.level.gender], noun: node.level.noun }) : words.open;
}

function Body({ result, asked, work, verdict, onOpen, onRemove }: DetailProps) {
  const p = usePalette();
  const wide = useWide();
  const openChanged = useOpenChanged(result);
  const name = shortName(result.place, work);
  const remove = <TextAction label={words.remove} onPress={onRemove} testID="search-remove" />;
  if (verdict === 'changed') {
    return (
      <SaidNot title={words.changed} body={fill(words.changedBody, { name, words: asked })}>
        <TextAction label={openChanged} onPress={onOpen} testID="search-open-changed" />
        {remove}
      </SaidNot>
    );
  }
  if (verdict === 'gone') {
    return (
      <SaidNot title={fill(words.gone, { name })} body={words.goneBody}>
        {remove}
      </SaidNot>
    );
  }
  if (verdict === 'unread') return <SaidNot body={fill(words.unreadOne, { names: name })}>{remove}</SaidNot>;
  const said = saidAs(result.text, result.at);
  const around = [prose(false), { fontSize: wide ? 16 : 18, lineHeight: wide ? 26 : 28, color: p.ink2 }];
  const before = contextLine(result.before);
  const after = contextLine(result.after);
  return (
    <View>
      <View style={{ paddingVertical: 14, gap: 8, borderTopWidth: 1, borderBottomWidth: 1, borderColor: p.line }}>
        {before ? <Text style={around}>{before}</Text> : null}
        <Text testID="search-sentence" style={[around, { color: p.ink }]}>
          {said.slice(0, said.length - result.text.length)}
          <Hits serif text={result.text} matches={result.matches} />
        </Text>
        {after ? <Text style={around}>{after}</Text> : null}
      </View>
      <View style={{ marginTop: 14, flexDirection: 'row' }}>
        <Btn small={wide} wide={!wide} variant="secondary" label={words.open} onPress={onOpen} testID="search-open" style={wide ? undefined : { flex: 1 }} />
      </View>
    </View>
  );
}

export function SearchDetail(props: DetailProps) {
  const p = usePalette();
  const wide = useWide();
  const head = headOf(props.result, props.work);
  // What became of a result is said by itself, with no name over it (MovilBuscarNotas).
  if (!wide) {
    return (
      <BoardDetail testID="search-detail" over={props.verdict ? undefined : head.over} title={props.verdict ? '' : head.title} onClose={props.onClose ?? (() => undefined)}>
        <Body {...props} />
      </BoardDetail>
    );
  }
  return (
    <SidePanel testID="search-detail" header={null} fromTop={false}>
      <View accessibilityLabel={words.detail} style={{ paddingTop: 16, paddingHorizontal: 6 }}>
        <View style={{ flexDirection: 'row', alignItems: 'flex-start', gap: 8, marginBottom: 14 }}>
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 12, lineHeight: 18, color: p.ink3 }}>{head.over}</Text>
            <Text accessibilityRole="header" style={{ marginTop: 2, fontSize: 16, lineHeight: 23, fontWeight: '600', color: p.ink }}>{head.title}</Text>
          </View>
          {props.onClose ? <IconButton name="x" label={words.closeDetail} color={p.ink2} onPress={props.onClose} testID="search-detail-x" /> : null}
        </View>
        <Body {...props} />
      </View>
    </SidePanel>
  );
}
