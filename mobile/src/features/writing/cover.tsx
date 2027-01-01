// The header image above the title, as the boards of the iPhone and the iPad draw it: whole and never cropped, with what failed
// over it, and with what touching it offers: a menu under it on the iPhone, a bar over it on the iPad.
import { useEffect, useEffectEvent, useRef, useState, type ComponentRef } from 'react';
import { Image, Pressable, Text, View, useWindowDimensions } from 'react-native';
import { es } from '@ui/copy/es';

import { actionsFor, drawnSize, problemWords, TALLEST, type ActionId, type Choice } from './cover-model';
import { fileUri } from '../../platform/file-names';
import type { CoverController, CoverSpot } from './use-cover';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Ring } from '../../ui/waits';

interface NoteAction {
  readonly label: string;
  readonly run: () => void;
  readonly testID: string;
}

export function Note({ text, actions, testID }: { text: string; actions: readonly NoteAction[]; testID: string }) {
  const p = usePalette();
  return (
    <View testID={testID} accessibilityRole="alert" style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', justifyContent: 'flex-end', gap: 4, paddingVertical: 8, paddingLeft: 14, paddingRight: 6, marginBottom: 12, borderRadius: 10, backgroundColor: p.panel }}>
      <Text style={{ flexGrow: 1, flexBasis: 180, fontSize: 14, lineHeight: 20, color: p.ink }}>{text}</Text>
      {actions.map((action) => (
        <Pressable key={action.testID} testID={action.testID} accessibilityRole="button" accessibilityLabel={action.label} onPress={action.run} style={{ minHeight: 44, paddingHorizontal: 8, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink2 }}>{action.label}</Text>
        </Pressable>
      ))}
    </View>
  );
}

function Saving() {
  const p = usePalette();
  return (
    <View testID="cover-saving" style={{ minHeight: 120, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: 8, marginBottom: 16, borderRadius: 12, borderWidth: 1.5, borderStyle: 'dashed', borderColor: p.line2, backgroundColor: p.panel }}>
      <Ring label={es.cover.saving} />
      <Text style={{ fontSize: 14, color: p.ink2 }}>{es.cover.saving}</Text>
    </View>
  );
}

/** What is said over the title: what failed, or that the file is not there. */
function Trouble({ cover, frozen, spot }: { cover: CoverController; frozen: boolean; spot: () => CoverSpot }) {
  const { failure, missing, device } = cover;
  if (failure) {
    const again = failure.again;
    const actions: NoteAction[] = [];
    if (failure.kind === 'notImage' || failure.kind === 'tooBig') actions.push({ label: es.cover.chooseOther, run: () => cover.show('sources', spot()), testID: 'cover-other' });
    if (again) actions.push({ label: es.cover.retry, run: again, testID: 'cover-retry' });
    return <Note testID="cover-failure" text={problemWords(failure.kind, device)} actions={actions} />;
  }
  if (!missing) return null;
  const actions: NoteAction[] = frozen
    ? []
    : [
        { label: es.cover.find, run: () => cover.show('sources', spot()), testID: 'cover-find' },
        { label: es.cover.remove, run: () => void cover.remove(), testID: 'cover-missing-remove' },
      ];
  return <Note testID="cover-missing" text={es.cover.missing} actions={actions} />;
}

/**
 * `column` is the width the image may take. `opens` asks for its menu once it is drawn (the screenshots), and the image is where
 * the menu and the sheets are placed.
 */
export function HeaderImage({ cover, frozen, opens }: { cover: CoverController; frozen: boolean; opens?: 'actions' | 'describe' | undefined }) {
  const p = usePalette();
  const window = useWindowDimensions();
  const [column, setColumn] = useState(0);
  const [natural, setNatural] = useState<{ width: number; height: number } | null>(null);
  const [at, setAt] = useState<CoverSpot>({ x: 16, y: 96, width: window.width - 32, height: 0 });
  const picture = useRef<ComponentRef<typeof View>>(null);
  const file = cover.missing ? null : cover.held.file;
  // A tall picture leaves the text half of the window at the least.
  const tallest = Math.min(TALLEST, window.height * 0.35);
  const size = natural ? drawnSize(natural.width, natural.height, column, tallest) : { width: column, height: Math.min(150, tallest) };

  const measure = (then: (spot: CoverSpot) => void) => picture.current?.measureInWindow((x, y, width, height) => then({ x, y, width, height }));
  const opened = useRef(false);
  const openAtLaunch = useEffectEvent(() => {
    if (!opens || opened.current || !natural) return undefined;
    opened.current = true;
    const timer = setTimeout(() => measure((spot) => cover.show(opens, spot)), 600);
    return () => clearTimeout(timer);
  });
  useEffect(() => openAtLaunch(), [opens, natural]);

  return (
    <View onLayout={(event) => setColumn(event.nativeEvent.layout.width)}>
      <Trouble cover={cover} frozen={frozen} spot={() => at} />
      {cover.saving ? <Saving /> : null}
      {file && !cover.saving ? (
        <Pressable
          testID="cover-image"
          accessibilityRole="imagebutton"
          accessibilityLabel={cover.held.cover?.alt || es.cover.actions}
          onPress={() =>
            measure((spot) => {
              setAt(spot);
              cover.show('actions', spot);
            })
          }
          style={{ alignSelf: 'center', marginBottom: 18 }}
        >
          <View ref={picture} collapsable={false} style={{ width: size.width, height: size.height, borderRadius: 12, overflow: 'hidden', backgroundColor: natural ? 'transparent' : p.panel }}>
            <Image
              testID="cover-picture"
              source={{ uri: fileUri(file) }}
              resizeMode="contain"
              onLoad={(event) => setNatural(event.nativeEvent.source)}
              onError={cover.lose}
              style={{ width: '100%', height: '100%' }}
            />
          </View>
        </Pressable>
      ) : null}
    </View>
  );
}

/** The rows of a menu, as the boards draw them: an icon, its word and a hair line between two. */
export function MenuRows<T extends string>({ rows, onPick }: { rows: readonly Choice<T>[]; onPick: (id: T) => void }) {
  const p = usePalette();
  return rows.map((row, index) => (
    <Pressable
      key={row.id}
      testID={`cover-${row.id}`}
      accessibilityRole="menuitem"
      accessibilityLabel={row.label}
      onPress={() => onPick(row.id)}
      style={({ pressed }) => ({ minHeight: 46, paddingHorizontal: 16, flexDirection: 'row', alignItems: 'center', gap: 12, borderTopWidth: index ? 1 : 0, borderTopColor: p.line, backgroundColor: pressed ? p.sunk : 'transparent' })}
    >
      <Icon name={row.icon} size={18} color={p.ink} />
      <Text maxFontSizeMultiplier={1.4} style={{ fontSize: 17, color: p.ink }}>{row.label}</Text>
    </Pressable>
  ));
}

/** The bar over the image on the iPad: the same words. */
export function ActionBar({ frozen, onPick }: { frozen: boolean; onPick: (id: ActionId) => void }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', gap: 2, padding: 4 }}>
      {actionsFor(frozen).map((action) => (
        <Pressable key={action.id} testID={`cover-${action.id}`} accessibilityRole="menuitem" accessibilityLabel={action.label} onPress={() => onPick(action.id)} style={{ minHeight: 36, paddingHorizontal: 10, justifyContent: 'center' }}>
          <Text style={{ fontSize: 14, fontWeight: '600', color: p.ink2 }}>{action.label}</Text>
        </Pressable>
      ))}
    </View>
  );
}
