// Tu voz (P14): how she writes today, how she wants to sound and the distance between the two, from the voice files of her space. Every
// trait has its own page; what she changes is saved as she leaves it, by the desktop's own `change_voice`. What the closes propose is
// decided by the Mac, and nothing changes until she does. «Pulir mi voz» lives in Ajustes.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Pressable, ScrollView, Text, View, useWindowDimensions } from 'react-native';
import type { CloseDecision, VoiceExample, VoiceKindView, VoicePending, VoiceSentence, VoiceView } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { Current, Distance, Ideal, Log, type Tab } from './overview';
import { ProposalCard, ProposalPage } from './proposal';
import { TraitEditor, type TraitTarget } from './trait';
import { useAi } from '../team/ai-context';
import { openPart } from '../../space/routes';
import { useSpace } from '../../space/space-context';
import { useVoiceProposals, type Proposals } from './use-voice-proposals';
import { useVoice, type Voices } from './use-voice';
import { useWork } from '../../space/use-work';
import { nowSeconds, zoneSeconds } from '../../platform/clock';
import { shellFor } from '../../platform/layout';
import { voiceCopy } from '../../copy/notebook-copy';
import { traitName } from './voice-model';
import { Detail } from '../../ui/wide';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Foot, IconButton } from '../../ui/kit';
import { Page } from '../../shell/page';
import { Quiet, Seg } from '../../ui/page-parts';
import { VoiceGaps } from '../../ui/skeletons';

const year = (): number => new Date((nowSeconds() + zoneSeconds()) * 1000).getUTCFullYear();

type Where = { readonly at: 'overview' } | { readonly at: 'trait'; readonly target: TraitTarget } | { readonly at: 'proposal'; readonly key: string };

const keyOf = (item: VoicePending): string => `${item.workId}/${item.branchId}/${item.id}`;

/** What a launch of a build made with EXPO_PUBLIC_E2E=1 opens: `tab=ideal`, `trait=0` (the first kind's trait), `proposal=1`. */
function useLaunch(): { tab: Tab; trait: number | null; proposal: boolean } {
  const asked = useLocalSearchParams<{ tab?: string; trait?: string; proposal?: string }>();
  const e2e = process.env.EXPO_PUBLIC_E2E === '1';
  return {
    tab: asked.tab === 'ideal' || asked.tab === 'distance' ? asked.tab : 'current',
    trait: e2e && asked.trait !== undefined ? Number(asked.trait) : null,
    proposal: e2e && asked.proposal === '1',
  };
}

function useSentences(): (query: string) => readonly VoiceSentence[] {
  const { space } = useSpace();
  return (query) => {
    try {
      return space ? (JSON.parse(space.voiceSentences(query)) as VoiceSentence[]) : [];
    } catch {
      return [];
    }
  };
}

function goToSentence(example: VoiceExample): void {
  if (example.at) openPart(example.at.workId, example.at.branchId, example.at.label);
}

function Notices({ view }: { view: VoiceView }) {
  const p = usePalette();
  const { standing } = useAi();
  if (standing === 'none') return <Text style={{ marginHorizontal: 4, marginBottom: 12, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{es.voice.noAi}</Text>;
  if (view.polish) return null;
  return (
    <Pressable accessibilityRole="link" onPress={() => router.navigate('/ajustes')} testID="polish-off" style={{ minHeight: 44, justifyContent: 'center', marginHorizontal: 4 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>
        {es.voice.polishOff} <Text style={{ color: p.moss }}>{es.voice.polishWhere}</Text>
      </Text>
    </Pressable>
  );
}

function tabs(): { value: Tab; label: string }[] {
  return [
    { value: 'current', label: voiceCopy.tabs.current },
    { value: 'ideal', label: voiceCopy.tabs.ideal },
    { value: 'distance', label: voiceCopy.tabs.distance },
  ];
}

interface OverviewProps {
  readonly voices: Voices;
  readonly view: VoiceView;
  readonly tab: Tab;
  readonly setTab: (tab: Tab) => void;
  readonly go: (where: Where) => void;
  readonly proposals: Proposals;
}

function Overview({ voices, view, tab, setTab, go, proposals }: OverviewProps) {
  const many = view.kinds.length > 1;
  const add = (kind: VoiceKindView) => go({ at: 'trait', target: { kind: kind.id, index: null } });
  const first = proposals.items[0];
  return (
    <>
      <Notices view={view} />
      {first ? <ProposalCard items={proposals.items} onOpen={() => go({ at: 'proposal', key: keyOf(first) })} /> : null}
      <Seg options={tabs()} value={tab} onChange={setTab} label={voiceCopy.title} />
      {voices.failed ? <Foot>{es.voice.failed}</Foot> : null}
      {view.kinds.map((kind) => {
        if (tab === 'current') return <Current key={kind.id} kind={kind} many={many} onTrait={(index) => go({ at: 'trait', target: { kind: kind.id, index } })} onAdd={() => add(kind)} />;
        if (tab === 'ideal') return <Ideal key={kind.id} kind={kind} many={many} year={year()} voices={voices} />;
        return <Distance key={kind.id} kind={kind} many={many} />;
      })}
      {tab === 'ideal' ? null : <Log view={view} year={year()} onRestore={(id) => view.kinds[0] && voices.change(view.kinds[0].id, () => ({ type: 'restore', id }))} />}
    </>
  );
}

/** `iPadVozRasgo`'s column: the way back, «Actual | Ideal» and the traits, the open one marked. */
function TraitList({ view, target, tab, setTab, go }: { view: VoiceView; target: TraitTarget; tab: Tab; setTab: (tab: Tab) => void; go: (where: Where) => void }) {
  const p = usePalette();
  return (
    <View testID="trait-list" style={{ width: 320, backgroundColor: p.panel, borderRightWidth: 1, borderRightColor: p.line }}>
      <Pressable accessibilityRole="button" onPress={() => go({ at: 'overview' })} testID="nav-back" style={{ minHeight: 50, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
        <Icon name="chevron-left" size={24} color={p.moss} />
        <Text style={{ fontSize: 17, color: p.moss }}>{voiceCopy.title}</Text>
      </Pressable>
      <ScrollView contentContainerStyle={{ paddingHorizontal: 12, paddingBottom: 24 }}>
        <Seg
          options={tabs().slice(0, 2)}
          value={tab}
          onChange={(next) => {
            setTab(next);
            if (next !== 'current') go({ at: 'overview' });
          }}
          label={voiceCopy.title}
        />
        {view.kinds.map((kind) => (
          <View key={kind.id}>
            {view.kinds.length > 1 ? <Text style={{ marginHorizontal: 8, marginTop: 10, fontSize: 11, fontWeight: '600', textTransform: 'uppercase', color: p.ink3 }}>{kind.name}</Text> : null}
            {kind.items.map((item, at) => {
              const on = target.kind === kind.id && target.index === at;
              return (
                <Pressable key={`${at}-${item.stamp}`} accessibilityRole="button" accessibilityState={{ selected: on }} onPress={() => go({ at: 'trait', target: { kind: kind.id, index: at } })} testID={`list-${kind.id}-${at}`} style={{ minHeight: 44, justifyContent: 'center', paddingHorizontal: 10, paddingVertical: 6, borderRadius: 8, backgroundColor: on ? p.mossTint : 'transparent' }}>
                  <Text style={{ fontSize: 15, color: p.ink }}>{traitName(item)}</Text>
                  {item.change ? <Text style={{ fontSize: 12, color: p.ink3 }}>{es.voice.change}</Text> : null}
                </Pressable>
              );
            })}
            <View style={{ alignItems: 'flex-start' }}>
              <Btn small variant="quiet" label={es.voice.addTrait} onPress={() => go({ at: 'trait', target: { kind: kind.id, index: null } })} testID={`list-add-${kind.id}`} />
            </View>
          </View>
        ))}
      </ScrollView>
    </View>
  );
}

export function Voice() {
  const { work } = useWork();
  const { standing } = useAi();
  const { width } = useWindowDimensions();
  const p = usePalette();
  const wide = shellFor(width) === 'sidebar';
  const launch = useLaunch();
  const voices = useVoice();
  const view = voices.view;
  const proposals = useVoiceProposals(view?.pending ?? [], voices.reload);
  const sentences = useSentences();
  const [tab, setTab] = useState<Tab>(launch.tab);
  const [chosen, setWhere] = useState<Where | null>(null);
  const [menu, setMenu] = useState(false);
  const go = (next: Where) => {
    setMenu(false);
    setWhere(next);
  };
  const launched: Where | null =
    launch.trait !== null && view?.kinds[0] ? { at: 'trait', target: { kind: view.kinds[0].id, index: launch.trait } } : launch.proposal && proposals.items[0] ? { at: 'proposal', key: keyOf(proposals.items[0]) } : null;
  const where: Where = chosen ?? launched ?? { at: 'overview' };
  const toOverview = () => go({ at: 'overview' });
  const leave = () => (router.canGoBack() ? router.back() : router.navigate('/tu'));
  const item = where.at === 'proposal' ? proposals.items.find((one) => keyOf(one) === where.key) : undefined;
  const kind = where.at === 'trait' ? view?.kinds.find((one) => one.id === where.target.kind) : undefined;

  const decide = async (choice: CloseDecision, notMe: boolean) => {
    if (!item || !(await proposals.decide(item, choice))) return;
    // «No soy yo» is also remembered, so that it is not proposed again.
    if (notMe) voices.decline(item.text);
    toOverview();
  };

  const trait =
    view && !view.blocked && kind && where.at === 'trait' ? (
      <TraitEditor voices={voices} kind={kind} target={where.target} year={year()} sentences={sentences} onSentence={goToSentence} onTarget={(target) => go(target ? { at: 'trait', target } : { at: 'overview' })} menu={menu} onMenuClose={() => setMenu(false)} />
    ) : null;
  const more = where.at === 'trait' && where.target.index !== null;

  if (trait && wide && view && where.at === 'trait') {
    return (
      <Detail tone="window" testID="voice">
        <View style={{ flex: 1, flexDirection: 'row' }}>
          <TraitList view={view} target={where.target} tab={tab} setTab={setTab} go={go} />
          <View style={{ flex: 1 }}>
            <View style={{ minHeight: 50, flexDirection: 'row', alignItems: 'center', justifyContent: 'flex-end', gap: 8, paddingHorizontal: 16 }}>
              {voices.failed ? <Text style={{ fontSize: 13, color: p.ink }}>{es.voice.failed}</Text> : voices.saved ? <Text testID="voice-saved" style={{ fontSize: 13, color: p.ink3 }}>{es.voice.saved}</Text> : null}
              {more ? <IconButton name="ellipsis" label={es.voice.more} onPress={() => setMenu(true)} testID="trait-more" /> : null}
            </View>
            <ScrollView keyboardShouldPersistTaps="handled" automaticallyAdjustKeyboardInsets contentContainerStyle={{ paddingHorizontal: 28, paddingBottom: 32 }}>
              <View style={{ width: '100%', maxWidth: 620, alignSelf: 'center' }}>{trait}</View>
            </ScrollView>
          </View>
        </View>
      </Detail>
    );
  }

  const sub = trait !== null || item !== undefined;
  const actions = more
    ? [{ label: es.voice.more, icon: 'ellipsis', onPress: () => setMenu(true), testID: 'trait-more' }]
    : !sub && tab === 'current' && view && !view.blocked && view.kinds[0]
      ? [{ label: es.voice.addTrait, icon: 'plus', onPress: () => go({ at: 'trait', target: { kind: view.kinds[0]?.id ?? '', index: null } }), testID: 'add-trait' }]
      : [];
  const body = () => {
    if (!view) return voices.unread ? <Quiet>{voiceCopy.failed}</Quiet> : <VoiceGaps />;
    if (view.blocked) return <Quiet>{voiceCopy.blocked}</Quiet>;
    if (item) return <ProposalPage key={keyOf(item)} item={item} standing={standing} busy={proposals.busy} failed={proposals.failed} onDecide={(choice, notMe) => void decide(choice, notMe)} />;
    if (trait) {
      return (
        <>
          {voices.failed ? <Foot>{es.voice.failed}</Foot> : null}
          {trait}
        </>
      );
    }
    return <Overview voices={voices} view={view} tab={tab} setTab={setTab} go={go} proposals={proposals} />;
  };
  return (
    <Page testID="voice" title={sub ? '' : voiceCopy.title} back={sub ? { label: voiceCopy.title, onPress: toOverview } : { label: wide ? (work?.title ?? voiceCopy.back) : voiceCopy.back, onPress: leave }} wideBack centered max={680} actions={actions}>
      {body()}
    </Page>
  );
}
