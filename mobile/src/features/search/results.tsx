// The results by place, in the order of the work; with hundreds, the branches and the roots folded by group (E89). The iPhone
// draws each place as a grouped list and opens a group in a list of its own; the iPad draws rows on the page and unfolds them there.
import { Pressable, Text, View } from 'react-native';
import type { SearchArea, SearchAreaResults, SearchGroup, SearchResult } from '@engine/bindings';

import { es, fill } from '@ui/copy/es';
import { listKey } from '@ui/rules/search/search';
import { type FaceWork, areaName, faceOf, saidAs } from '@ui/rules/search/search-faces';
import type { SearchSession, SearchState } from './search-model';
import { usePalette } from '../../theme/palette';
import { useWide } from '../../ui/board';
import { Icon } from '../../ui/Icon';
import '../../ui/icons';
import { Group, prose, Row, Sec } from '../../ui/kit';
import { Hits } from './found';

const words = es.search;

export interface ResultsProps {
  readonly session: SearchSession;
  readonly state: SearchState;
  readonly work: FaceWork;
  /** The one drawn as chosen: the iPad's, whose detail is at the right. */
  readonly chosen: number | null;
  readonly onPress: (result: SearchResult) => void;
  /** «Por episodios, en orden de lectura». */
  readonly order: string;
}

interface LineProps {
  readonly result: SearchResult;
  readonly work: FaceWork;
  readonly chosen: boolean;
  readonly first: boolean;
  /** It stands in a list of one group, which is named over it: the row does not say where its branch is. */
  readonly grouped: boolean;
  readonly onPress: (result: SearchResult) => void;
}

/** One result: what it is in, the little said beside it, and its sentence. A screen reader reads the three apart. */
function Line({ result, work, chosen, first, grouped, onPress }: LineProps) {
  const p = usePalette();
  const wide = useWide();
  const face = faceOf(result, work, { grouped });
  // What stands before the sentence itself: «Claude: », a field's label.
  const said = saidAs(result.text, result.at);
  const before = said.slice(0, said.length - result.text.length);
  const card = wide && chosen;
  return (
    <Pressable
      testID={`result-${result.ordinal}`}
      accessibilityRole="button"
      accessibilityState={{ selected: chosen }}
      accessibilityLabel={[face.title, face.small, `${before}${result.text}`].filter(Boolean).join('. ')}
      onPress={() => onPress(result)}
      style={{
        minHeight: 44,
        flexDirection: 'row',
        gap: 12,
        paddingVertical: wide ? 11 : 10,
        paddingHorizontal: wide ? 15 : 16,
        marginHorizontal: wide ? -15 : 0,
        borderRadius: card ? 12 : 0,
        borderWidth: wide ? 1 : 0,
        borderColor: card ? p.line2 : 'transparent',
        backgroundColor: card ? p.raised : 'transparent',
      }}
    >
      {first || wide ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      {wide ? (
        <View style={{ paddingTop: 2 }}>
          <Icon name={face.icon} size={15} color={p.ink3} />
        </View>
      ) : null}
      <View style={{ flex: 1, minWidth: 0 }}>
        <Text style={{ lineHeight: wide ? 18 : 20 }}>
          <Text style={{ fontSize: wide ? 13 : 15, fontWeight: '600', color: p.ink }}>{face.title}</Text>
          {face.small ? <Text style={{ fontSize: wide ? 12 : 13, color: p.ink3 }}>{`  ${face.small}`}</Text> : null}
        </Text>
        <Text style={[prose(false), { marginTop: 2, fontSize: wide ? 16 : 17, lineHeight: 25, color: p.ink }]}>
          {before}
          <Hits serif text={result.text} matches={result.matches} />
        </Text>
      </View>
    </Pressable>
  );
}

/** The rows of one list, and «Ver 45 más» under them. */
export function ResultList({ session, work, chosen, onPress, area, group, count }: Pick<ResultsProps, 'session' | 'work' | 'chosen' | 'onPress'> & { area: SearchArea; group: string | null; count: number }) {
  const p = usePalette();
  const wide = useWide();
  const key = listKey(area, group);
  const rows = session.resultsOf(key);
  const rest = session.restOf(key, count);
  const lines = rows.map((result, index) => <Line key={result.ordinal} result={result} work={work} chosen={result.ordinal === chosen} first={index === 0} grouped={group !== null} onPress={onPress} />);
  return (
    <>
      {wide ? <View>{lines}</View> : rows.length ? <View style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>{lines}</View> : null}
      {rest > 0 ? (
        <Pressable testID={`search-more-${key}`} accessibilityRole="button" onPress={() => void session.more(area, group)} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: wide ? 20 : 16 }}>
          <Text style={{ fontSize: wide ? 12 : 15, fontWeight: '600', color: wide ? p.ink2 : p.moss }}>{fill(words.more, { count: String(rest) })}</Text>
        </Pressable>
      ) : null}
    </>
  );
}

/** A folded group of the iPad, which unfolds where it is. */
function Fold({ props, area, group }: { props: ResultsProps; area: SearchArea; group: SearchGroup }) {
  const p = usePalette();
  const open = props.state.open.has(listKey(area, group.id));
  return (
    <>
      <Pressable
        testID={`search-group-${group.id}`}
        accessibilityRole="button"
        accessibilityLabel={`${group.label}, ${group.count}`}
        accessibilityState={{ expanded: open }}
        onPress={() => void props.session.toggle(area, group.id)}
        style={{ minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 10, borderTopWidth: 1, borderTopColor: p.line }}
      >
        <Icon name={open ? 'chevron-down' : 'chevron-right'} size={14} color={p.ink2} />
        <Text style={{ flex: 1, fontSize: 14, fontWeight: '600', color: p.ink }}>{group.label}</Text>
        <Text style={{ fontSize: 13, color: p.ink3 }}>{group.count}</Text>
      </Pressable>
      {open ? (
        <View style={{ paddingLeft: 14 }}>
          <ResultList session={props.session} work={props.work} chosen={props.chosen} onPress={props.onPress} area={area} group={group.id} count={group.count} />
        </View>
      ) : null}
    </>
  );
}

function Grouped({ props, found }: { props: ResultsProps; found: SearchAreaResults }) {
  const wide = useWide();
  if (wide) return found.groups.map((group) => <Fold key={group.id} props={props} area={found.area} group={group} />);
  return (
    <Group testID={`search-groups-${found.area}`}>
      {found.groups.map((group) => (
        <Row key={group.id} title={group.label} meta={String(group.count)} chevron="right" onPress={() => void props.session.enterGroup({ area: found.area, group: group.id, title: group.label })} testID={`search-group-${group.id}`} />
      ))}
    </Group>
  );
}

function Section({ props, found }: { props: ResultsProps; found: SearchAreaResults }) {
  const p = usePalette();
  const wide = useWide();
  const name = areaName(found.area, props.work.materialName);
  const grouped = found.groups.length > 0;
  // A filtered folded place says only how it is ordered.
  const headed = props.state.filter === null || !grouped;
  return (
    <View testID={`search-area-${found.area}`}>
      {!headed ? null : wide ? (
        <Text accessibilityRole="header" style={{ marginTop: 26, marginBottom: 4, fontSize: 13, fontWeight: '600', color: p.ink }}>
          {name}
          <Text style={{ fontWeight: '400', color: p.ink3 }}>{`  ${found.count}`}</Text>
        </Text>
      ) : (
        <Sec>{fill(words.chip, { name, count: String(found.count) })}</Sec>
      )}
      {grouped && props.state.filter === 'branches' ? (
        <Text style={{ marginTop: 14, marginBottom: 8, marginHorizontal: wide ? 0 : 4, fontSize: wide ? 12 : 13, color: p.ink3 }}>{props.order}</Text>
      ) : null}
      {grouped ? <Grouped props={props} found={found} /> : <ResultList session={props.session} work={props.work} chosen={props.chosen} onPress={props.onPress} area={found.area} group={null} count={found.count} />}
    </View>
  );
}

export function SearchResults(props: ResultsProps) {
  const { answer, filter } = props.state;
  if (!answer || props.state.failed) return null;
  return answer.report.areas.filter((found) => filter === null || found.area === filter).map((found) => <Section key={found.area} props={props} found={found} />);
}
