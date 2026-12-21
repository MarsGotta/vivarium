// The work's documents as views (P19): the Escaleta, the Semilla, the Tono, Dónde estamos and the practice guide. Each is plain
// Markdown that the view only reads; «Texto» opens the same file in the writing screen, and the few changes a view makes are edits of
// the author's own paragraph through the engine's store.
import { router, useFocusEffect, useLocalSearchParams } from 'expo-router';
import { useCallback, useMemo, useRef, useState } from 'react';
import { Alert } from 'react-native';

import { Donde } from '../docs/donde';
import { DocFrame, ReadState, goBack, type SegmentOption } from '../docs/chrome';
import { Escaleta } from '../docs/escaleta';
import { Guia } from '../docs/guia';
import { Semilla } from '../docs/semilla';
import { Tono } from '../docs/tono';
import { useDocView } from '../lib/use-doc';
import { useRead } from '../lib/use-read';
import { useSpace } from '../lib/space-context';
import { nowSeconds, zoneSeconds } from '../model/clock';
import { DOCUMENT_FILES, GUIDE_ID, docCopy, docTitle, guideModel, outlineModel, toneModel, whereModel, zeedModel, type DocKind } from '../model/docs';
import { unitOf } from '../model/library';
import { IconButton } from '../ui/kit';
import { es } from '@ui/copy/es';
import { placeName } from '@ui/rules/notebook';
import type { DocumentViewData, WhereWeAreView, WorkView } from '@engine/bindings';

export const DOC_KINDS: readonly DocKind[] = ['zeed', 'tone', 'outline', 'whereWeAre', 'guide'];

/** Where each document's way back goes, by its label: the board's. */
function backOf(kind: DocKind, from: string | undefined): { label: string; route: string } {
  switch (kind) {
    case 'outline':
      return { label: 'Ramas', route: '/ramas' };
    case 'whereWeAre':
      return { label: 'Cuaderno', route: '/cuaderno' };
    case 'guide':
      return { label: 'Tú', route: '/tu' };
    default:
      return from === 'raices' ? { label: 'Raíces', route: '/raices' } : { label: 'Ramas', route: '/ramas' };
  }
}

/** Opens the same file in the writing screen: the plain text of the document. */
function openText(kind: DocKind, work: string) {
  router.push({ pathname: '/escribir', params: { work: kind === 'guide' ? '' : work, part: kind === 'guide' ? GUIDE_ID : DOCUMENT_FILES[kind], title: docTitle[kind] } });
}

export function openPart(work: string, id: string, title: string) {
  router.push({ pathname: '/escribir', params: { work, part: id, title } });
}

export function Document() {
  const params = useLocalSearchParams<{ doc?: string; work?: string; from?: string; mode?: string }>();
  const kind = (DOC_KINDS as readonly string[]).includes(params.doc ?? '') ? (params.doc as DocKind) : 'zeed';
  const { current, reading } = useSpace();
  const work = params.work ?? current?.id ?? '';
  const back = backOf(kind, params.from);
  const frame = {
    testID: `doc-${kind}`,
    title: docTitle[kind],
    back: { label: back.label, onPress: () => goBack(back.route) },
    onText: () => openText(kind, work),
  };
  const view = reading?.views[work] ?? null;
  const author = reading?.author ?? '';
  if (kind === 'whereWeAre') return <WhereDocument frame={frame} work={work} view={view} />;
  return <ReadDocument kind={kind} frame={frame} work={work} view={view} author={author} initialMode={params.mode === 'tablero' ? 'tablero' : 'recorrido'} />;
}

type Frame = Pick<Parameters<typeof DocFrame>[0], 'testID' | 'title' | 'back' | 'onText'>;

function ReadDocument({ kind, frame, work, view, author, initialMode }: { kind: Exclude<DocKind, 'whereWeAre'>; frame: Frame; work: string; view: WorkView | null; author: string; initialMode: 'recorrido' | 'tablero' }) {
  const { data, failed, reload, act } = useDocView(kind, work);
  const [mode, setMode] = useState<'recorrido' | 'tablero'>(initialMode);
  const now = nowSeconds();
  const savedAt = data?.updatedAt ?? 0;
  const says = (change: ReturnType<typeof act>) => {
    if (change === 'conflict') Alert.alert(docCopy.conflict);
    else if (change === 'failed') Alert.alert(docCopy.failedAction);
  };
  if (kind === 'outline') {
    const options: SegmentOption<string>[] = [
      { value: 'recorrido', label: docCopy.recorrido },
      { value: 'tablero', label: docCopy.tablero },
      { value: 'text', label: docCopy.text },
    ];
    const outline = data?.view.kind === 'outline' ? data.view : null;
    return (
      <DocFrame {...frame} switchOptions={options} switchValue={mode} onSwitch={(value) => setMode(value as 'recorrido' | 'tablero')} switchWidth={300} phoneNav={
          <>
            <IconButton name="sliders-horizontal" label="Hilos que se ven" disabled />
            <IconButton name="plus" label="Episodio" disabled />
          </>
        }>
        {outline?.outline ? (
          <Escaleta view={outline.outline} model={outlineModel(outline.outline)} mode={mode} notes={outline.view.notes} onOpenPart={(id, label) => openPart(work, id, label)} onOpenBoard={() => setMode('tablero')} onMode={setMode} onText={frame.onText} />
        ) : data ? (
          <ReadState failed={false} onRetry={reload} />
        ) : (
          <ReadState failed={failed} onRetry={reload} />
        )}
      </DocFrame>
    );
  }
  return (
    <DocFrame {...frame}>
      {data ? (
        <Body kind={kind} data={data} work={work} view={view} author={author} now={now} savedAt={savedAt} act={(action) => says(act(action))} />
      ) : (
        <ReadState failed={failed} onRetry={reload} />
      )}
    </DocFrame>
  );
}

function Body({ kind, data, work, view, author, now, savedAt, act }: { kind: Exclude<DocKind, 'whereWeAre' | 'outline'>; data: DocumentViewData; work: string; view: WorkView | null; author: string; now: number; savedAt: number; act: (action: never) => void }) {
  const doc = data.view;
  const decide = (blockId: string) => act({ kind: 'decide', blockId } as never);
  const discard = (blockId: string) =>
    Alert.alert(es.docViews.discardQuestion, es.docViews.discardBody, [
      { text: es.docViews.discardCancel, style: 'cancel' },
      { text: es.docViews.discardConfirm, style: 'destructive', onPress: () => act({ kind: 'discard', blockId } as never) },
    ]);
  if (kind === 'zeed' && doc.kind === 'zeed') {
    const model = zeedModel(doc.zeed, savedAt, now);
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
  const first = useRef(true);
  const { reload } = read;
  useFocusEffect(
    useCallback(() => {
      if (first.current) first.current = false;
      else reload();
    }, [reload]),
  );
  const model = useMemo(
    () => (read.value && view ? whereModel(read.value, unitOf(view) ?? undefined, current?.title ?? view.title, (place) => placeName(place, { nodes: view.nodes, documents: view.documents })) : null),
    [read.value, view, current?.title],
  );
  return (
    <DocFrame {...frame}>
      {model ? (
        <Donde
          model={model}
          onWrite={(id) => {
            const node = view?.nodes.find((found) => found.id === id);
            openPart(work, id, node?.label ?? '');
          }}
          onOutline={() => router.push({ pathname: '/documento', params: { doc: 'outline', work } })}
          onDecisions={() => router.push('/decisiones')}
          onPractice={() => router.push({ pathname: '/documento', params: { doc: 'guide' } })}
        />
      ) : (
        <ReadState failed={read.failed} onRetry={reload} />
      )}
    </DocFrame>
  );
}
