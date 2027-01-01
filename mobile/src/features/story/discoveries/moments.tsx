// «Momentos»: each time somebody finds something out, by when it happens, and first what does not add up. A press shows it; a
// slide on one that is to come chooses where; holding it offers the root and taking the person out.
import { firmWord } from '@ui/rules/phrases';
import { useSpace } from '../../../space/space-context';
import { useState, type ReactNode } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';
import type { Discoveries } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { fill } from '@ui/copy/es';
import { type Glance, type Row, type Whose, glances, groups, nameOf } from '@ui/rules/story/discoveries';

import { useLaunchStep } from '../../../platform/launch-step';
import { usePalette, withAlpha } from '../../../theme/palette';
import { ActionMenu } from '../../../ui/action-menu';
import { Btn, Group, Row as ListRow, Sec, prose } from '../../../ui/kit';
import { Ini, Link, Slide } from './bits';

export interface MomentsProps {
  readonly read: Discoveries;
  readonly whose: Whose;
  /** The row or the glance the panel is open on. */
  readonly chosen: string | null;
  readonly unsaved: string | null;
  readonly onOpen: (row: Row) => void;
  readonly onRoot: (id: string) => void;
  readonly onRemove: (row: Row) => void;
  readonly onPart: (at: number) => void;
  readonly onGlance: (kind: 'answer' | 'choose' | 'yes' | 'go', glance: Glance) => void;
}

/** The hairline over a row of a card, from the text's side; the first row has none. */
function Rule({ inset }: { inset: number | undefined }) {
  const p = usePalette();
  return inset === undefined ? null : <View style={{ position: 'absolute', top: 0, left: inset, right: 0, height: 1, backgroundColor: p.line }} />;
}

/** The circles, the name, what happens and what stands at the right: what a row and a thing to look at share. */
function Told({ circles, title, bold, text, end }: { circles: Row['circles']; title: string; bold: string; text: string; end: ReactNode }) {
  const p = usePalette();
  // With the large sizes of iOS three columns would break the words: the circles and the part go over the text.
  const stacked = useWindowDimensions().fontScale > 1.6;
  return (
    <View style={{ flexDirection: stacked ? 'column' : 'row', alignItems: stacked ? 'flex-start' : 'center', gap: stacked ? 6 : 12, paddingVertical: 10, paddingHorizontal: 16 }}>
      <View style={{ flexDirection: 'row', width: circles.length > 1 ? 30 + (circles.length - 1) * 16 : 30 }}>
        {circles.map((circle, at) => (
          <View key={circle.id} style={{ marginLeft: at ? -14 : 0 }}>
            <Ini circle={circle} />
          </View>
        ))}
      </View>
      <View style={{ flex: stacked ? undefined : 1, alignSelf: stacked ? 'stretch' : undefined }}>
        <Text style={[prose(), { fontSize: 18, lineHeight: 24, color: p.ink }]}>{title}</Text>
        <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink3 }}>
          <Text style={{ fontWeight: '600', color: p.ink }}>{bold}</Text>
          {text ? ` ${text}` : ''}
        </Text>
      </View>
      {end}
    </View>
  );
}

function When({ row }: { row: Row }) {
  const p = usePalette();
  if (row.ask) return <Text style={{ fontSize: 14, fontWeight: '600', color: p.moss }}>{copy.pickCircle}</Text>;
  return (
    <View style={{ alignItems: 'flex-end' }}>
      <Text style={{ fontSize: 14, color: p.ink2 }}>{row.part}</Text>
      {row.draft ? <Text style={{ fontSize: 12, color: p.ink3 }}>{copy.draft}</Text> : null}
    </View>
  );
}

function MomentRow({ row, props, onMenu, separator }: { row: Row; props: MomentsProps; onMenu: (row: Row, x: number, y: number) => void; separator?: number }) {
  const p = usePalette();
  const id = `moment-${row.secret}-${row.who.join('+')}-${row.pending ? 'to' : 'done'}`;
  const line = (
    <Pressable
      testID={id}
      accessibilityRole="button"
      accessibilityState={{ selected: props.chosen === row.key }}
      accessibilityLabel={[row.title, row.bold, row.text, row.ask ? copy.choose : row.part].filter(Boolean).join(', ')}
      onPress={() => props.onOpen(row)}
      onLongPress={row.pending ? (event) => onMenu(row, event.nativeEvent.pageX, event.nativeEvent.pageY) : undefined}
      style={{ minHeight: 56, backgroundColor: props.chosen === row.key ? withAlpha(p.mossRgb, 0.08) : 'transparent' }}
    >
      <Told circles={row.circles} title={row.title} bold={row.bold} text={row.text} end={<When row={row} />} />
      {props.unsaved === row.key ? <Text accessibilityRole="alert" style={{ paddingLeft: 58, paddingBottom: 8, fontSize: 13, color: p.ink }}>{copy.saveFailed}</Text> : null}
    </Pressable>
  );
  return (
    <View>
      {row.pending ? (
        <Slide testID={`slide-${id}`} label={copy.pickCircle} onSlide={() => props.onOpen(row)}>
          {line}
        </Slide>
      ) : line}
      {row.gone ? (
        <View style={{ paddingLeft: 58 }}>
          <Link label={row.gone.go} onPress={() => props.onPart(row.gone!.part)} testID={`${id}-gone`} />
        </View>
      ) : null}
      <Rule inset={separator} />
    </View>
  );
}

/** What can be done with one thing to look at. */
function ways(glance: Glance, onGlance: MomentsProps['onGlance']): { kind: Parameters<MomentsProps['onGlance']>[0]; label: string }[] {
  if (glance.go) return [{ kind: 'go', label: fill(copy.goTo, { part: glance.part }) }];
  if (glance.published) return [{ kind: 'yes', label: copy.yes }, { kind: 'choose', label: copy.other }];
  if (glance.kind === 'knowsFirst') return [{ kind: 'choose', label: copy.choose }];
  return [{ kind: 'choose', label: copy.choose }, { kind: 'answer', label: copy.fine }];
}

/** «publicada», or «aprobada» where the part is firm without having gone out, as its level says it. */
function usePartMark(part: string): string {
  const { reading, current } = useSpace();
  const nodes = current ? reading?.views[current.id]?.nodes : undefined;
  return firmWord(nodes?.find((node) => node.id === part));
}

function GlanceRow({ glance, props, separator }: { glance: Glance; props: MomentsProps; separator?: number }) {
  const p = usePalette();
  const mark = usePartMark(glance.partId);
  return (
    <View style={{ backgroundColor: props.chosen === glance.key ? withAlpha(p.mossRgb, 0.08) : 'transparent', paddingBottom: 8 }}>
      <Pressable testID={`glance-${glance.secret}-${glance.kind}`} accessibilityRole="button" accessibilityLabel={[glance.title, glance.bold, glance.text].join(', ')} onPress={() => props.onGlance('choose', glance)}>
        <Told
          circles={glance.circles}
          title={glance.title}
          bold={glance.bold}
          text={glance.text}
          end={
            <View style={{ alignItems: 'flex-end' }}>
              <Text style={{ fontSize: 14, color: p.ink2 }}>{glance.part}</Text>
              {glance.published ? <Text style={{ fontSize: 12, color: p.ink3 }}>{mark}</Text> : null}
            </View>
          }
        />
      </Pressable>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8, paddingLeft: 58, paddingRight: 16 }}>
        {ways(glance, props.onGlance).map((way) => (
          <Btn key={way.kind} small variant={way.kind === 'yes' || way.kind === 'go' ? 'secondary' : 'quiet'} label={way.label} onPress={() => props.onGlance(way.kind, glance)} testID={`glance-${way.kind}-${glance.secret}`} style={{ minHeight: 44 }} />
        ))}
      </View>
      <Rule inset={separator} />
    </View>
  );
}

function Glances({ props }: { props: MomentsProps }) {
  const found = glances(props.read, props.whose);
  if (!found.length) return null;
  return (
    <View testID="glances">
      <Sec>{copy.look}</Sec>
      <Group>
        {found.map((glance) => (
          <GlanceRow key={glance.key} glance={glance} props={props} />
        ))}
      </Group>
    </View>
  );
}

/** «Ya pasó», a row of its own that opens what has happened under it. */
function Past({ count, open, onOpen, readerOnly }: { count: number; open: boolean; onOpen: () => void; readerOnly: boolean }) {
  return (
    <Group style={{ marginTop: 8 }}>
      <ListRow testID="past" title={readerOnly ? copy.pastReaderShort : copy.pastShort} meta={String(count)} chevron={open ? 'down' : 'right'} onPress={onOpen} />
    </Group>
  );
}

export function Moments(props: MomentsProps) {
  const p = usePalette();
  const [pastOpen, setPastOpen] = useState(false);
  const [menu, setMenu] = useState<{ row: Row; x: number; y: number } | null>(null);
  const found = groups(props.read, props.whose);
  const nothing = found.length || glances(props.read, props.whose).length || !props.whose ? '' : fill(copy.nothing, { name: nameOf(props.read, props.whose) });
  const done = props.whose === null && found.length > 0 && found.every((group) => group.id === 'past');
  const first = found.flatMap((group) => group.rows).find((row) => row.pending);
  useLaunchStep('moment-menu', () => first && setMenu({ row: first, x: 120, y: 420 }), first !== undefined);
  return (
    <View testID="moments">
      <Glances props={props} />
      {found.map((group) => (
        <View key={group.id} testID={`group-${group.id}`}>
          {group.id === 'past' ? <Past count={group.rows.length} open={pastOpen} onOpen={() => setPastOpen(!pastOpen)} readerOnly={props.read.readerOnly} /> : <Sec>{group.title}</Sec>}
          {group.id !== 'past' || pastOpen ? (
            <Group style={group.id === 'past' ? { marginTop: 8 } : undefined}>
              {group.rows.map((row) => (
                <MomentRow key={row.key} row={row} props={props} onMenu={(one, x, y) => setMenu({ row: one, x, y })} />
              ))}
            </Group>
          ) : null}
        </View>
      ))}
      {nothing ? <Text style={{ marginTop: 20, fontSize: 15, color: p.ink3 }}>{nothing}</Text> : null}
      {done ? <Text style={{ marginTop: 20, fontSize: 15, color: p.ink3 }}>{copy.allDone}</Text> : null}
      {menu ? (
        <ActionMenu
          testID="moment-menu"
          at={{ x: menu.x, y: menu.y }}
          onClose={() => setMenu(null)}
          actions={[
            { label: copy.chooseMenu, testID: 'menu-choose', onPress: () => props.onOpen(menu.row) },
            { label: copy.openRoot, testID: 'menu-root', onPress: () => props.onRoot(menu.row.secret) },
            { label: fill(copy.remove, { name: nameOf(props.read, menu.row.who[0] ?? '') }), danger: true, testID: 'menu-remove', onPress: () => props.onRemove(menu.row) },
          ]}
        />
      ) : null}
    </View>
  );
}
