// The work's documents as views (P19): the Escaleta, the Semilla, the Tono, Dónde estamos and the practice guide. Each is plain
// Markdown that the view only reads; «Texto» opens the same file in the writing screen, and the few changes a view makes are edits of
// the author's own paragraph through the engine's store.
import { useNamedEarly } from '../discoveries/named-early';
import { router, useLocalSearchParams } from 'expo-router';
import { useMemo } from 'react';
import { Alert } from 'react-native';

import { DocHead, H1, useWide } from '../docs/chrome';
import { Donde } from '../docs/donde';
import { DocFrame, ReadState, goBack } from '../docs/frame';
import { DocumentGaps, TodayGaps } from '../ui/skeletons';
import { Guia } from '../docs/guia';
import { Semilla } from '../docs/semilla';
import { Tono } from '../docs/tono';
import { useDocView } from '../lib/use-doc';
import { useRead } from '../lib/use-read';
import { useNarrative } from '../lib/use-narrative';
import { useSpace } from '../lib/space-context';
import { nowSeconds, zoneSeconds } from '../model/clock';
import { tabs } from '../model/copy';
import { DOCUMENT_FILES, GUIDE_ID, docCopy, docTitle, guideModel, toneModel, whereModel, zeedModel, type DocKind } from '../model/docs';
import { unitOf } from '../model/library';
import { OutlineDocument } from './OutlineDocument';
import { es } from '@ui/copy/es';
import { placeName } from '@ui/rules/notebook';
import type { DocumentViewData, WhereWeAreView, WorkView } from '@engine/bindings';

export const DOC_KINDS: readonly DocKind[] = ['zeed', 'tone', 'outline', 'whereWeAre', 'guide'];

/** Where each document's way back goes, by its label: the pages of the Árbol head Ramas, and the guide is the author's, in Tú. */
function backOf(kind: DocKind): { label: string; route: string } {
  return kind === 'guide' ? { label: tabs.tu, route: '/tu' } : { label: tabs.ramas, route: '/ramas' };
}

/** Opens the same file in the writing screen: the plain text of the document. */
function openText(kind: DocKind, work: string) {
  router.push({ pathname: '/escribir', params: { work: kind === 'guide' ? '' : work, part: kind === 'guide' ? GUIDE_ID : DOCUMENT_FILES[kind], title: docTitle[kind] } });
}

export function openPart(work: string, id: string, title: string) {
  router.push({ pathname: '/escribir', params: { work, part: id, title } });
}

export function Document() {
  const params = useLocalSearchParams<{ doc?: string; work?: string; mode?: string }>();
  const kind = (DOC_KINDS as readonly string[]).includes(params.doc ?? '') ? (params.doc as DocKind) : 'zeed';
  const { current, reading } = useSpace();
  const work = params.work ?? current?.id ?? '';
  const back = backOf(kind);
  const view = reading?.views[work] ?? null;
  const frame = {
    testID: `doc-${kind}`,
    // The order is called as the work calls it: «Índice» in one, «Escaleta» in another.
    title: view?.documents.find((item) => item.kind === kind)?.name ?? docTitle[kind],
    back: { label: back.label, onPress: () => goBack(back.route) },
    onText: () => openText(kind, work),
    places: kind !== 'guide',
  };
  const author = reading?.author ?? '';
  if (kind === 'whereWeAre') return <WhereDocument frame={frame} work={work} view={view} />;
  return <ReadDocument kind={kind} frame={frame} work={work} view={view} author={author} initialMode={params.mode === 'tablero' ? 'tablero' : 'recorrido'} />;
}

/** A document before it is read: on the iPhone, where the bar does not name it, what is known of it stays over the shape of the rest. */
function Unread({ kind }: { kind: Exclude<DocKind, 'outline'> }) {
  const wide = useWide();
  if (kind === 'whereWeAre') {
    return (
      <>
        {wide ? null : <DocHead icon="map-pin">{es.documentPage.eyebrow.whereWeAre}</DocHead>}
        <TodayGaps />
      </>
    );
  }
  if (wide) return <DocumentGaps />;
  return (
    <>
      {kind === 'zeed' ? <DocHead icon="sprout">{es.zeedView.eyebrow}</DocHead> : null}
      {kind === 'tone' ? <DocHead icon="audio-lines">{es.toneView.eyebrow}</DocHead> : null}
      {kind === 'zeed' ? null : <H1>{kind === 'tone' ? es.toneView.title : es.guideView.title}</H1>}
      <DocumentGaps titled={false} />
    </>
  );
}

type Frame = Pick<Parameters<typeof DocFrame>[0], 'testID' | 'title' | 'back' | 'onText' | 'places'>;

function ReadDocument({ kind, frame, work, view, author, initialMode }: { kind: Exclude<DocKind, 'whereWeAre'>; frame: Frame; work: string; view: WorkView | null; author: string; initialMode: 'recorrido' | 'tablero' }) {
  const { data, failed, reload, act } = useDocView(kind, work);
  const now = nowSeconds();
  const savedAt = data?.updatedAt ?? 0;
  const says = (change: ReturnType<typeof act>) => {
    if (change === 'conflict') Alert.alert(docCopy.conflict);
    else if (change === 'failed') Alert.alert(docCopy.failedAction);
  };
  if (kind === 'outline') {
    return <OutlineDocument frame={frame} work={work} data={data} failed={failed} reload={reload} initialMode={initialMode} onOpenPart={openPart} />;
  }
  return (
    <DocFrame {...frame}>
      {data ? (
        <Body kind={kind} data={data} work={work} view={view} author={author} now={now} savedAt={savedAt} act={(action) => says(act(action))} />
      ) : (
        <ReadState failed={failed} onRetry={reload} gaps={<Unread kind={kind} />} />
      )}
    </DocFrame>
  );
}

function Body({ kind, data, work, view, author, now, savedAt, act }: { kind: Exclude<DocKind, 'whereWeAre' | 'outline'>; data: DocumentViewData; work: string; view: WorkView | null; author: string; now: number; savedAt: number; act: (action: never) => void }) {
  const doc = data.view;
  const narrative = useNarrative(work);
  const decide = (blockId: string) => act({ kind: 'decide', blockId } as never);
  const discard = (blockId: string) =>
    Alert.alert(es.docViews.discardQuestion, es.docViews.discardBody, [
      { text: es.docViews.discardCancel, style: 'cancel' },
      { text: es.docViews.discardConfirm, style: 'destructive', onPress: () => act({ kind: 'discard', blockId } as never) },
    ]);
  if (kind === 'zeed' && doc.kind === 'zeed') {
    const model = zeedModel(doc.zeed, savedAt, now, narrative ? undefined : { title: view?.title ?? '' });
    return <Semilla model={model} onDecide={decide} onDiscard={discard} onOpen={(to) => router.push({ pathname: '/documento', params: { doc: to, work } })} />;
  }
  if (kind === 'tone' && doc.kind === 'tone') {
    return <Tono model={toneModel(doc.tone, view?.title ?? '', author, savedAt, now)} work={view?.title ?? ''} onDial={(blockId, value) => act({ kind: 'dial', blockId, value } as never)} onVoice={() => router.push('/voz')} />;
  }
  if (kind === 'guide' && doc.kind === 'guide') {
    return <Guia model={guideModel(doc.guide, author, savedAt, now)} onSettle={(blockId) => act({ kind: 'settle', blockId } as never)} onCheck={(blockId, item, checked) => act({ kind: 'check', blockId, item, checked } as never)} />;
  }
  return null;
}

function WhereDocument({ frame, work, view }: { frame: Frame; work: string; view: WorkView | null }) {
  const { space, current } = useSpace();
  const read = useRead<WhereWeAreView>(space && work ? () => JSON.parse(space.whereWeAreView(work, nowSeconds(), zoneSeconds())) as WhereWeAreView : null, [space, work]);
  const { reload } = read;
  const early = useNamedEarly(work, null, read.value);
  const model = useMemo(
    () => (read.value && view ? whereModel(read.value, unitOf(view) ?? undefined, current?.title ?? view.title, (place) => placeName(place, { nodes: view.nodes, documents: view.documents })) : null),
    [read.value, view, current?.title],
  );
  return (
    <DocFrame {...frame}>
      {model ? (
        <Donde
          model={model}
          early={early}
          onWrite={(id) => {
            const node = view?.nodes.find((found) => found.id === id);
            openPart(work, id, node?.label ?? '');
          }}
          onOutline={() => router.push({ pathname: '/documento', params: { doc: 'outline', work } })}
          onDecisions={() => router.push('/decisiones')}
          onPractice={() => router.push({ pathname: '/documento', params: { doc: 'guide' } })}
        />
      ) : (
        <ReadState failed={read.failed} onRetry={reload} gaps={<Unread kind="whereWeAre" />} />
      )}
    </DocFrame>
  );
}
