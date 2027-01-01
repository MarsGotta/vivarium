// P15 Ajustes, as its boards draw it: Conexiones (the Mac, reached over the same Wi-Fi or Tailscale, and Claude and Codex «en el Mac»),
// La IA («Qué modelo hace cada tarea» and «Pulir mi voz», the Mac's settings), Escribir (the system's dictation, her dictionary and the
// norm rules, the look of the app and of her text) and Archivos. The rows open their pages (`settings-pages.tsx`).
import { router, useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useEffectEvent, useRef, useState } from 'react';
import { ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { VoiceView } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useCloud } from '../cloud/cloud-context';
import { useHub } from '../phone/hub-context';
import { useLook } from '../../space/look-context';
import { shareRecord } from './share-record';
import { useRead } from '../../space/use-read';
import { useSpace } from '../../space/space-context';
import { useSync } from '../phone/use-sync';
import { hub as words, settings, startOver, sync as syncWords, you, tabs } from '../../copy/copy';
import { rowWord } from '../cloud/cloud-model';
import { shellFor } from '../../platform/layout';
import { appearanceLabel, textMeta } from './settings-model';
import { settingsCopy as copy } from '../../copy/settings-copy';
import { stateText } from '../phone/status';
import { leftRows } from '../phone/sync';
import { parseVoice } from '../voice/voice-model';
import { voiceCopy } from '../../copy/notebook-copy';
import { usePalette } from '../../theme/palette';
import { Btn, Foot, Group, IconButton, Row, Sec, prose } from '../../ui/kit';
import { DatumGap } from '../../ui/skeletons';
import './settings-icons';
import { Detail, SideRow } from '../../ui/wide';
import { LargeTitle, NavBar, PhoneBody, PhoneScreen } from '../../ui/phone';
import { useInsets } from '../../ui/insets';
import { TextButton } from '../../ui/roots-kit';
import { useNames } from '../phone/ConflictSheet';
import { HealthSheet, useHealth } from '../story/Health';
import { PairingSheet } from '../phone/PairingSheet';
import { PageBody, pageOf, pageTitle, type PageLaunch, type SettingsPage } from './settings-pages';
import { StartOverSheet } from './StartOverSheet';
import { PolishSwitch } from '../voice/PolishSwitch';
import { usePolish } from '../voice/use-polish';

/** Whether this device holds the copy of a space of the Mac's: then another one cannot come until it leaves. */
function useHolds(): boolean {
  const { mac } = useHub();
  const { space, reading } = useSpace();
  const { state } = useSync();
  if (!mac || !space) return false;
  return state.based || (reading?.works.length ?? 0) > 0 || space.linkedSpace() !== undefined;
}

function Connections({ device }: { device: 'iPhone' | 'iPad' }) {
  const { mac, state, facts, refresh } = useHub();
  const sync = useSync();
  const holds = useHolds();
  const [pairing, setPairing] = useState(false);
  const [leaving, setLeaving] = useState(false);
  // Looking again when the screen opens: the Mac may have come back since the app last met it.
  const lookAgain = useEffectEvent(() => void refresh());
  useEffect(() => lookAgain(), []);
  const checking = state.kind === 'checking';
  const offline = state.kind !== 'connected' && !checking;
  const known = (value: boolean | null | undefined) => (value == null ? words.unknown : value ? words.connected : words.notConnected);
  // What the Mac has not said yet waits by itself; what it said before stays while it is asked again.
  const rowOf = (value: boolean | null | undefined) => (checking && value == null ? { trailing: <DatumGap /> } : { meta: offline ? words.unknown : known(value) });
  return (
    <>
      <Group testID="connections">
        <Row
          title={words.mac}
          detail={mac?.name}
          meta={state.kind === 'none' || checking ? undefined : stateText(state)}
          trailing={
            checking ? <DatumGap /> : state.kind === 'none' || state.kind === 'forgotten' ? (
              <Btn small variant="secondary" label={words.macConnect} onPress={() => setPairing(true)} testID="connect-mac" />
            ) : undefined
          }
          testID="mac-row"
        />
        {sync.line.kind !== 'none' ? (
          <Row
            title={sync.line.text}
            detail={sync.line.detail}
            warn={sync.line.kind === 'choose'}
            chevron={sync.line.kind === 'choose' ? 'right' : undefined}
            onPress={sync.line.kind === 'choose' ? sync.openSheet : undefined}
            testID="sync-state"
          />
        ) : null}
        <Row title={words.claude} detail={words.onTheMac} {...rowOf(facts?.claude)} testID="claude-row" />
        <Row title={words.codex} detail={words.onTheMac} {...rowOf(facts?.codex)} testID="codex-row" />
        {holds ? <Row title={startOver.row} chevron="right" onPress={() => setLeaving(true)} testID="start-over" /> : null}
      </Group>
      <NotPassed />
      <PairingSheet visible={pairing} onClose={() => setPairing(false)} />
      <StartOverSheet visible={leaving} onClose={() => setLeaving(false)} device={device} />
    </>
  );
}

/** What did not travel between the phone and the Mac, each with its reason; nothing when all of it did. */
function NotPassed() {
  const { state } = useSync();
  const { rows, more } = leftRows(state, useNames());
  if (rows.length === 0) return null;
  return (
    <>
      <Sec>{syncWords.left.title}</Sec>
      <Group testID="sync-left">
        {rows.map((row) => (
          <Row key={row.key} title={row.name} detail={row.why} meta={row.where} testID={`left-${row.key}`} />
        ))}
      </Group>
      {more ? <Foot>{more}</Foot> : null}
    </>
  );
}

/** «La IA»: the models of the tasks and «Pulir mi voz», both kept by the Mac. */
export function TheAi({ onOpen }: { onOpen: (page: SettingsPage) => void }) {
  const { space } = useSpace();
  const voice = useRead<VoiceView>(() => (space ? parseVoice(space.voice()) : undefined), [space]);
  const { row, press, busy } = usePolish(voice.value?.polish ?? false, voice.reload);
  return (
    <>
      <Sec>{copy.ai}</Sec>
      <Group testID="ai-group">
        <Row title={es.settings.perTask} chevron="right" onPress={() => onOpen('models')} testID="row-models" />
        <Row dimmed={!row.enabled} title={voiceCopy.polish} trailing={<PolishSwitch row={row} busy={busy} />} onPress={() => void press()} testID="polish-settings" />
      </Group>
      {row.note ? <Foot>{row.note}</Foot> : null}
    </>
  );
}

/** «Escribir»: the system's dictation (information, not a choice), her dictionary and the rules, and the look. */
function Writing({ onOpen }: { onOpen: (page: SettingsPage) => void }) {
  const { appearance, text } = useLook();
  return (
    <>
      <Sec>{copy.write}</Sec>
      <Group testID="write-group">
        <Row title={copy.dictation} meta={copy.dictationSystem} testID="row-dictation" />
        <Row title={copy.spelling} detail={copy.spellingDetail} chevron="right" onPress={() => onOpen('spelling')} testID="row-spelling" />
        <Row title={copy.appearance} meta={appearanceLabel(appearance)} chevron="right" onPress={() => onOpen('appearance')} testID="row-appearance" />
        <Row title={copy.text} meta={textMeta(text)} chevron="right" onPress={() => onOpen('text')} testID="row-text" />
      </Group>
    </>
  );
}

/** Where her space is on this device, and its copy in the cloud. */
function Files() {
  const { status } = useCloud();
  const cloud = rowWord(status);
  return (
    <>
      <Sec>{settings.files}</Sec>
      <Group>
        <Row title={settings.folder} meta={settings.folderAt} testID="files-row" />
        <Row title={es.cloud.title} meta={cloud.word} warn={cloud.warns} chevron="right" onPress={() => router.push('/copia')} testID="cloud-row" />
        <Row title={copy.shareRecord} onPress={shareRecord} testID="share-record" />
      </Group>
    </>
  );
}

/** The page a launch opens (`page=models`) and what it asks of it (`choose=…`), the screenshots' and journeys' way in. */
function useLaunch(): { page: SettingsPage | null; launch: PageLaunch | undefined } {
  const params = useLocalSearchParams<{ page?: string; choose?: string }>();
  const page = pageOf(params.page);
  const launch = process.env.EXPO_PUBLIC_E2E === '1' && params.choose ? { choose: params.choose } : undefined;
  return { page, launch };
}

export function Settings() {
  const { width } = useWindowDimensions();
  const asked = useLaunch();
  const [page, setPage] = useState<SettingsPage | null>(asked.page);
  if (shellFor(width) === 'tabs') {
    return (
      <PhoneScreen testID="settings">
        <NavBar
          back={page ? { label: copy.back, onPress: () => setPage(null) } : { label: tabs.tu, onPress: () => router.navigate('/tu') }}
          title={page ? undefined : <NavTitle text={settings.title} />}
        />
        {/* A page's title can be longer than the bar holds («Qué modelo hace cada tarea»): it is the page's large title. */}
        {page ? <LargeTitle>{pageTitle(page)}</LargeTitle> : null}
        <PhoneBody>
          {page ? (
            <PageBody page={page} launch={page === asked.page ? asked.launch : undefined} />
          ) : (
            <>
              <Sec first>{settings.connections}</Sec>
              <Connections device="iPhone" />
              <TheAi onOpen={setPage} />
              <Writing onOpen={setPage} />
              <Files />
            </>
          )}
        </PhoneBody>
      </PhoneScreen>
    );
  }
  return <WideSettings page={page} onPage={setPage} launch={page === asked.page ? asked.launch : undefined} />;
}

type Section = 'connections' | 'ai' | 'write' | 'appearance' | 'files';

/** The side column's section a page belongs to. */
function sectionOf(page: SettingsPage | null): Section {
  if (page === null) return 'connections';
  return page === 'models' ? 'ai' : page === 'appearance' ? 'appearance' : 'write';
}

/**
 * The iPad's Ajustes, as its board draws it: the sections in the 320 point side column under «Ajustes» in Literata, and the page of
 * the one she is on beside it, with «Hecho» in its bar. Salud opens over the list as the board's popover; «Apariencia» opens its page.
 */
function WideSettings({ page, onPage, launch }: { page: SettingsPage | null; onPage: (page: SettingsPage | null) => void; launch: PageLaunch | undefined }) {
  const p = usePalette();
  const insets = useInsets();
  const list = useRef<React.ComponentRef<typeof ScrollView>>(null);
  const [at, setAt] = useState<Partial<Record<Section, number>>>({});
  const [section, setSection] = useState<Section>(sectionOf(page));
  // `?health=1` opens Salud at once, as on Tú: the screenshots' way to it.
  const { health: opened } = useLocalSearchParams<{ health?: string }>();
  const [health, setHealth] = useState(opened === '1');
  const healthRead = useHealth();
  const warnings = healthRead.rows?.length ?? 0;
  const go = useCallback(
    (next: Section) => {
      setSection(next);
      if (next === 'appearance') {
        onPage('appearance');
        return;
      }
      onPage(null);
      setTimeout(() => list.current?.scrollTo({ y: at[next] ?? 0 }), 0);
    },
    [at, onPage],
  );
  const open = (next: SettingsPage) => {
    setSection(sectionOf(next));
    onPage(next);
  };
  const mark = (name: Section) => (event: { nativeEvent: { layout: { y: number } } }) => {
    const y = event.nativeEvent.layout.y;
    setAt((known) => (known[name] === y ? known : { ...known, [name]: y }));
  };
  const sides: readonly { id: Section; icon: string; title: string }[] = [
    { id: 'connections', icon: 'plug', title: settings.connections },
    { id: 'ai', icon: 'sparkles', title: copy.ai },
    { id: 'write', icon: 'pen-line', title: copy.write },
    { id: 'appearance', icon: 'sun-moon', title: copy.appearance },
    { id: 'files', icon: 'folder', title: settings.files },
  ];
  return (
    <View style={{ flex: 1, flexDirection: 'row' }}>
      <View testID="settings-sections" style={{ width: 320, backgroundColor: p.panel, borderRightWidth: 1, borderRightColor: p.line, paddingTop: insets.top }}>
        <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 10 }}>
          <Text accessibilityRole="header" style={[prose(true, 22), { paddingLeft: 10, fontSize: 22, color: p.ink }]}>
            {settings.title}
          </Text>
        </View>
        <ScrollView contentContainerStyle={{ paddingHorizontal: 10, paddingVertical: 4 }}>
          {sides.map((side) => (
            <SideRow key={side.id} icon={side.icon} title={side.title} current={section === side.id} onPress={() => go(side.id)} testID={`section-${side.id}`} />
          ))}
          <SideRow icon="heart-pulse" title={you.health} warn={warnings > 0} onPress={() => setHealth(true)} testID="open-health" />
        </ScrollView>
      </View>
      <Detail tone="window" testID="settings">
        <View style={{ height: 50, flexDirection: 'row', alignItems: 'center', gap: 4, paddingHorizontal: 12 }}>
          {page ? <IconButton name="chevron-left" label={copy.back} onPress={() => onPage(null)} testID="nav-back" /> : null}
          <Text accessibilityRole="header" numberOfLines={1} style={{ paddingLeft: page ? 0 : 8, flexShrink: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {page ? pageTitle(page) : sides.find((side) => side.id === section)?.title}
          </Text>
          <View style={{ flex: 1 }} />
          <TextButton label={settings.done} onPress={() => router.navigate('/ramas')} testID="settings-done" />
        </View>
        <ScrollView ref={list} contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 24 }}>
          <View style={{ maxWidth: 600 }}>
            {page ? (
              <PageBody page={page} launch={launch} />
            ) : (
              <>
                <View onLayout={mark('connections')}>
                  <Sec first>{settings.connections}</Sec>
                  <Connections device="iPad" />
                </View>
                <View onLayout={mark('ai')}>
                  <TheAi onOpen={open} />
                </View>
                <View onLayout={mark('write')}>
                  <Writing onOpen={open} />
                </View>
                <View onLayout={mark('files')}>
                  <Files />
                </View>
              </>
            )}
          </View>
        </ScrollView>
      </Detail>
      <HealthSheet visible={health} onClose={() => setHealth(false)} health={healthRead} />
    </View>
  );
}

function NavTitle({ text }: { text: string }) {
  const p = usePalette();
  return (
    <Text accessibilityRole="header" numberOfLines={1} maxFontSizeMultiplier={1.2} style={{ flexShrink: 1, textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>
      {text}
    </Text>
  );
}
