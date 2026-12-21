// Tu voz (P14): how she writes today, how she wants to sound and the distance between the two, from the voice files of her space. She can
// edit the first two by hand, written through the engine's store. «Pulir mi voz» is the desktop's setting, kept by the Mac: the switch
// asks the Mac to change it (through the queue when the Mac is away) and shows it as the Mac last said, with what waits under it.
import { router, useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { Text, TextInput, View } from 'react-native';

import { useAi } from '../lib/ai-context';
import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { nowSeconds, zoneSeconds } from '../model/clock';
import { polishCall, polishPress, polishRow } from '../model/entries';
import { voiceCopy } from '../model/notebook-copy';
import { gapCards, hasVoice, logRows, parseVoice, passageCards, traitRows, traitsText } from '../model/voice';
import { usePalette } from '../theme/palette';
import { Btn, Card, Foot, Group, Row, Sec, prose } from '../ui/kit';
import { Page, Quiet, Seg, Switch } from '../ui/page';
import type { VoiceKindView, VoiceView } from '@engine/bindings';

type Tab = 'current' | 'ideal' | 'distance';

const year = (): number => new Date((nowSeconds() + zoneSeconds()) * 1000).getUTCFullYear();

/** `.vm-q` in a card: a passage she marked as «esto es», and where it is from. */
function Passage({ text, meta }: { text: string; meta: string }) {
  const p = usePalette();
  return (
    <Card style={{ marginBottom: 10 }}>
      <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.inkSoft }]}>{text}</Text>
      <Text style={{ marginTop: 4, fontSize: 13, lineHeight: 21, color: p.ink3 }}>{meta}</Text>
    </Card>
  );
}

function Field({ label, value, onChange, lines }: { label: string; value: string; onChange: (text: string) => void; lines: number }) {
  const p = usePalette();
  return (
    <TextInput
      accessibilityLabel={label}
      value={value}
      onChangeText={onChange}
      multiline
      spellCheck={false}
      style={{ minHeight: lines * 24 + 24, padding: 12, borderRadius: 12, backgroundColor: p.raised, fontSize: 16, lineHeight: 24, color: p.ink, textAlignVertical: 'top' }}
    />
  );
}

function Kind({ kind, tab, many, editing, draft, setDraft }: { kind: VoiceKindView; tab: Tab; many: boolean; editing: boolean; draft: string; setDraft: (text: string) => void }) {
  const p = usePalette();
  const passages = passageCards(kind, year());
  const heading = <Sec first={!many}>{kind.name}</Sec>;
  if (tab === 'current') {
    const traits = traitRows(kind);
    return (
      <>
        {heading}
        {editing ? (
          <Field label={voiceCopy.traitsField} value={draft} onChange={setDraft} lines={5} />
        ) : traits.length > 0 ? (
          <Group>
            {traits.map((trait, at) => (
              <Row key={at} title={trait.title} detail={trait.detail ?? undefined} />
            ))}
          </Group>
        ) : (
          <Foot>{voiceCopy.emptyCurrent}</Foot>
        )}
        {passages[0] && !editing ? (
          <>
            <Sec>{voiceCopy.passage}</Sec>
            <Passage {...passages[0]} />
          </>
        ) : null}
      </>
    );
  }
  if (tab === 'ideal') {
    return (
      <>
        {heading}
        {editing ? (
          <Field label={voiceCopy.declared} value={draft} onChange={setDraft} lines={4} />
        ) : kind.declared ? (
          <Card style={{ marginBottom: 10 }}>
            <Text style={[prose(false), { fontSize: 16, lineHeight: 24, color: p.inkSoft }]}>{kind.declared}</Text>
          </Card>
        ) : passages.length === 0 ? (
          <Foot>{voiceCopy.emptyIdeal}</Foot>
        ) : null}
        {editing
          ? null
          : passages.map((passage, at) => (
              <Passage key={at} {...passage} />
            ))}
      </>
    );
  }
  const gaps = gapCards(kind);
  return (
    <>
      {heading}
      {gaps.length > 0 ? (
        gaps.map((gap, at) => (
          <Card key={at} style={{ marginBottom: 10 }}>
            <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{gap.title}</Text>
            <Text style={[prose(false), { marginTop: 4, fontSize: 16, lineHeight: 24, color: p.inkSoft }]}>
              «{gap.before}
              {gap.cut ? <Text style={{ textDecorationLine: 'line-through', color: p.ink3 }}>{gap.cut}</Text> : null}
              {gap.after}»
            </Text>
            <Text style={{ marginTop: 4, fontSize: 13, lineHeight: 21, color: p.ink3 }}>{gap.meta}</Text>
          </Card>
        ))
      ) : (
        <Foot>{voiceCopy.emptyDistance}</Foot>
      )}
    </>
  );
}

/** «Pulir mi voz»: the switch as the Mac keeps it, and what she asked of it that waits for the Mac. */
function Polish({ known, onChanged, pressAtLaunch }: { known: boolean; onChanged: () => void; pressAtLaunch: boolean }) {
  const { standing, queue, client, refresh, onSent } = useAi();
  const row = polishRow(known, queue, standing);
  // How the Mac keeps it is read when the screen opens, and the phone keeps the answer.
  useEffect(() => {
    if (standing === 'ready' && client) void client.ask(polishCall(null), false).then(onChanged);
  }, [standing, client, onChanged]);
  useEffect(() => onSent((sent) => (sent.conversationId === 'polish' ? onChanged() : undefined)), [onSent, onChanged]);
  const press = useCallback(async () => {
    if (!client || !row.enabled) return;
    const next = polishPress(row);
    if (next.kind === 'discard') client.discard(next.id);
    else await client.submit(polishCall(next.polish), '');
    refresh();
    onChanged();
  }, [client, row, refresh, onChanged]);
  const pressed = useRef(false);
  useEffect(() => {
    // A launch presses once the switch can be pressed: the Mac is known once the hub has read it.
    if (!pressAtLaunch || pressed.current || !client || !row.enabled) return;
    pressed.current = true;
    void press();
  }, [pressAtLaunch, client, row.enabled, press]);
  return (
    <>
      <Sec>{voiceCopy.polish}</Sec>
      <Group>
        <Row dimmed={!row.enabled} title={voiceCopy.polishRow} detail={voiceCopy.polishDetail} trailing={<Switch on={row.on} />} onPress={() => void press()} testID="polish-voice" />
      </Group>
      {row.note ? <Foot>{row.note}</Foot> : null}
    </>
  );
}

export function Voice() {
  const { space, work } = useWork();
  const { tab: asked, polish: launchPolish } = useLocalSearchParams<{ tab?: string; polish?: string }>();
  const [tab, setTab] = useState<Tab>(asked === 'ideal' || asked === 'distance' ? asked : 'current');
  const [drafts, setDrafts] = useState<Record<string, string> | null>(null);
  const [failed, setFailed] = useState(false);
  const read = useRead<VoiceView>(space ? () => parseVoice(space.voice()) : null, [space]);
  const view = read.value;
  const editable = tab !== 'distance' && view !== null && !view.blocked;
  const startEditing = () => {
    if (!view) return;
    setDrafts(Object.fromEntries(view.kinds.map((kind) => [kind.id, tab === 'current' ? traitsText(kind) : kind.declared])));
    setFailed(false);
  };
  const save = () => {
    if (!space || !view || !drafts) return;
    try {
      for (const kind of view.kinds) {
        const before = tab === 'current' ? traitsText(kind) : kind.declared;
        const next = drafts[kind.id] ?? before;
        if (next.trim() !== before.trim()) space.editVoice(tab === 'ideal', next, kind.id);
      }
      setDrafts(null);
      read.reload();
    } catch {
      setFailed(true);
    }
  };
  const editing = drafts !== null;
  const shown = view ? view.kinds.filter((kind) => view.kinds.length === 1 || hasVoice(kind) || editing) : [];
  return (
    <Page
      testID="voice"
      title={voiceCopy.title}
      back={{ label: work?.title ?? voiceCopy.back, onPress: () => (router.canGoBack() ? router.back() : router.navigate('/tu')) }}
      wideBack
      centered
      max={680}
      actions={[{ label: voiceCopy.edit, icon: 'pencil', onPress: editable && !editing ? startEditing : undefined, disabled: !editable || editing, testID: 'edit-voice' }]}
    >
      {view ? (
        view.blocked ? (
          <Quiet>{voiceCopy.blocked}</Quiet>
        ) : (
          <>
            <Seg
              options={[
                { value: 'current', label: voiceCopy.tabs.current },
                { value: 'ideal', label: voiceCopy.tabs.ideal },
                { value: 'distance', label: voiceCopy.tabs.distance },
              ]}
              value={tab}
              onChange={(next) => {
                setTab(next);
                setDrafts(null);
              }}
              label={voiceCopy.title}
            />
            {shown.map((kind) => (
              <Kind
                key={kind.id}
                kind={kind}
                tab={tab}
                many={view.kinds.length > 1}
                editing={editing}
                draft={drafts?.[kind.id] ?? ''}
                setDraft={(text) => setDrafts((now) => ({ ...(now ?? {}), [kind.id]: text }))}
              />
            ))}
            {editing ? (
              <View style={{ marginTop: 12, flexDirection: 'row', gap: 8 }}>
                <Btn small label={voiceCopy.save} onPress={save} testID="save-voice" />
                <Btn small variant="quiet" label={voiceCopy.cancel} onPress={() => setDrafts(null)} />
              </View>
            ) : null}
            {failed ? <Foot>{voiceCopy.saveFailed}</Foot> : null}
            <Polish known={view.polish} onChanged={read.reload} pressAtLaunch={process.env.EXPO_PUBLIC_E2E === '1' && launchPolish === '1'} />
            {view.log.length > 0 ? (
              <>
                <Sec>{voiceCopy.log}</Sec>
                <Group>
                  {logRows(view.log, year()).map((entry, at) => (
                    <Row key={at} title={entry.text} meta={entry.day} />
                  ))}
                </Group>
              </>
            ) : null}
          </>
        )
      ) : read.failed ? (
        <Quiet>{voiceCopy.failed}</Quiet>
      ) : null}
    </Page>
  );
}
