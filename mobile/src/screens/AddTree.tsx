// «Añadir árbol» (`iPhoneAnadirArbol`): the folders of the space that are not in the library, what each holds and whether it can be
// brought in. Nothing changes here: «Seguir» opens the bring-in, which first shows what becomes what.
import { router } from 'expo-router';
import { useCallback, useEffect, useState } from 'react';
import { Pressable, Text, View } from 'react-native';

import { es, fill } from '@ui/copy/es';
import { folderLine } from '@ui/rules/library';
import type { FolderOffer } from '@engine/bindings';

import { useSpace } from '../lib/space-context';
import { library } from '../model/copy';
import { offered } from '../model/library';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { Foot, Group, Row } from '../ui/kit';
import { Sheet } from '../ui/sheet';
import { AnswerWait, WaitButton } from '../ui/waits';

const copy = es.library.add;

interface Found {
  readonly offers: readonly FolderOffer[] | null;
  readonly failed: boolean;
  readonly again: () => void;
}

function useOffers(): Found {
  const { space } = useSpace();
  const [offers, setOffers] = useState<readonly FolderOffer[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [round, setRound] = useState(0);
  useEffect(() => {
    let there = true;
    setFailed(false);
    Promise.resolve(space?.folderOffers())
      .then((json) => there && setOffers(offered(JSON.parse(json ?? '[]') as FolderOffer[])))
      .catch(() => there && setFailed(true));
    return () => {
      there = false;
    };
  }, [space, round]);
  return { offers, failed, again: useCallback(() => setRound((n) => n + 1), []) };
}

/** `.lb-c`: one folder, chosen as a radio; one that cannot be brought in is seen and cannot be chosen. */
function Folder({ offer, chosen, onPress, first }: { offer: FolderOffer; chosen: boolean; onPress: () => void; first: boolean }) {
  const p = usePalette();
  const off = offer.can === 'unknown';
  const holds = folderLine(offer.holds);
  const can = copy.can[offer.can];
  return (
    <Pressable
      testID={`folder-${offer.folder}`}
      accessibilityRole="radio"
      accessibilityState={{ checked: chosen, disabled: off }}
      accessibilityLabel={`${offer.name}. ${holds}. ${can}`}
      disabled={off}
      onPress={onPress}
      style={{ flexDirection: 'row', gap: 12, paddingVertical: 11, paddingHorizontal: 16, borderTopWidth: first ? 0 : 1, borderTopColor: p.line, opacity: off ? 0.5 : 1 }}
    >
      <Icon name="folder" size={18} color={p.moss} />
      <View style={{ flex: 1 }}>
        <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{offer.name}</Text>
        <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{`${holds}\n${can}`}</Text>
      </View>
      <View style={{ width: 18 }}>{chosen ? <Icon name="check" size={18} color={p.moss} /> : null}</View>
    </Pressable>
  );
}

function Folders({ offers, chosen, choose }: { offers: readonly FolderOffer[]; chosen: string | null; choose: (folder: string) => void }) {
  const p = usePalette();
  const text = { fontSize: 15, lineHeight: 21, color: p.ink2 };
  if (offers.length === 0) {
    return (
      <View testID="add-nothing" style={{ alignItems: 'center', gap: 6, paddingVertical: 18 }}>
        <Icon name="folder-open" size={24} color={p.ink3} />
        <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
          {copy.nothing}
        </Text>
        <Text style={[text, { textAlign: 'center' }]}>{copy.nothingNote}</Text>
      </View>
    );
  }
  return (
    <>
      <Text testID="add-found" style={{ fontSize: 15, lineHeight: 21, color: p.ink2, marginHorizontal: 4, marginBottom: 10 }}>
        {fill(offers.length === 1 ? copy.found.one : copy.found.many, { n: String(offers.length) })}
      </Text>
      <View accessibilityRole="radiogroup" accessibilityLabel={copy.folders} style={{ borderRadius: 12, backgroundColor: p.raised, overflow: 'hidden' }}>
        {offers.map((offer, index) => (
          <Folder key={offer.folder} offer={offer} first={index === 0} chosen={chosen === offer.folder} onPress={() => choose(offer.folder)} />
        ))}
      </View>
    </>
  );
}

export function AddTree({ onClose }: { onClose: () => void }) {
  const p = usePalette();
  const { offers, failed, again } = useOffers();
  const [picked, setPicked] = useState<string | null>(null);
  const importable = offers?.filter((offer) => offer.can === 'import') ?? [];
  const chosen = picked ?? importable[0]?.folder ?? null;
  const go = (params: { folder: string } | { pick: string }) => {
    onClose();
    router.push({ pathname: '/traer', params });
  };
  const note = chosen ? copy.note.import : offers?.length ? copy.note.unknown : null;
  return (
    <Sheet onClose={onClose} testID="add-tree" window>
      <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 44 }}>
        <Pressable testID="add-cancel" accessibilityRole="button" onPress={onClose} style={{ flex: 1, minHeight: 44, justifyContent: 'center' }}>
          <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 17, color: p.moss }}>{copy.cancel}</Text>
        </Pressable>
        <Text accessibilityRole="header" maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
          {copy.title}
        </Text>
        <Pressable testID="add-go" accessibilityRole="button" accessibilityState={{ disabled: !chosen }} disabled={!chosen} onPress={() => chosen && go({ folder: chosen })} style={{ flex: 1, minHeight: 44, justifyContent: 'center', alignItems: 'flex-end', opacity: chosen ? 1 : 0.4 }}>
          <Text maxFontSizeMultiplier={1.2} style={{ fontSize: 17, fontWeight: '600', color: p.moss }}>{copy.goOn}</Text>
        </Pressable>
      </View>
      <View style={{ marginTop: 8 }}>
        {failed ? (
          <View testID="add-failed" style={{ gap: 8, marginHorizontal: 4 }}>
            <Text accessibilityRole="alert" style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>
              {copy.failed}
            </Text>
            <WaitButton small variant="secondary" label={es.waits.retry} doing={copy.looking} work={again} testID="add-retry" />
          </View>
        ) : offers ? (
          <Folders offers={offers} chosen={chosen} choose={setPicked} />
        ) : (
          <AnswerWait testID="add-looking" who="" title={copy.looking} />
        )}
        {offers?.length && note ? <Foot>{note}</Foot> : null}
      </View>
      <View style={{ marginTop: 16 }}>
        <Group>
          <Row icon="folder-open" title={copy.other} chevron="right" testID="add-other" onPress={() => go({ pick: '1' })} />
        </Group>
      </View>
    </Sheet>
  );
}
