// A thing of the material, read (P18): what it is, its pictures or its PDF, its lines, and what she can do with one of them.
import type { CanonDocumentView, CanonLineView, MaterialUse } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { usedWords } from '@ui/rules/material';
import { router } from 'expo-router';
import { useState } from 'react';
import { Image, Linking, Pressable, Text, View } from 'react-native';
import { WebView } from 'react-native-webview';

import { useLaunchStep } from '../lib/launch-step';
import { useSpace } from '../lib/space-context';
import { thingHeader } from '../model/material';
import { usePalette } from '../theme/palette';
import { useBrought } from '../ui/bring';
import { AppModal } from '../ui/modal';
import { useInsets } from '../ui/insets';
import { Btn, Foot, Group, IconButton, Row, Sec } from '../ui/kit';
import type { Spot } from '../ui/sheet';
import { Elsewhere } from './material-elsewhere';
import { gaveUp } from '../lib/record';

const words = es.material;

/** Where a file the material keeps is, as an address a picture or a page takes; null when it is not on this device. */
function useFileAddress(work: string): (media: string) => string | null {
  const { space } = useSpace();
  return (media) => {
    const path = space?.materialFile(work, media);
    return path ? `file://${path.split('/').map(encodeURIComponent).join('/')}` : null;
  };
}

/** Whether the file a thing keeps did not reach this device. A file that is here and may not be opened is not that. */
function useAbsent(work: string, document: CanonDocumentView['document']): boolean {
  const { space } = useSpace();
  if (!document.media) return false;
  const beside = document.media.replace(/^material\//, '');
  return (space?.missingBeside?.(work, document.id, [beside]).length ?? 0) > 0;
}

/**
 * The PDF, drawn by what iOS already has to preview it. The file came from outside: the page runs no script, reads that one file and
 * goes nowhere. Every address is let through to the one question below, so that none of them is ever handed to the system.
 */
function Pdf({ address, title, onClose }: { address: string; title: string; onClose: () => void }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <AppModal visible animationType="slide" onRequestClose={onClose}>
      <View testID="material-pdf" style={{ flex: 1, paddingTop: insets.top, backgroundColor: p.window }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', paddingHorizontal: 8 }}>
          <Text numberOfLines={1} style={{ flex: 1, paddingLeft: 8, fontSize: 17, fontWeight: '600', color: p.ink }}>{title}</Text>
          <IconButton name="x" label={words.close} onPress={onClose} testID="material-pdf-close" />
        </View>
        <WebView
          testID="material-pdf-view"
          source={{ uri: address }}
          originWhitelist={['*']}
          onShouldStartLoadWithRequest={(request) => request.url === address}
          allowingReadAccessToURL={address}
          javaScriptEnabled={false}
          domStorageEnabled={false}
          allowFileAccessFromFileURLs={false}
          allowUniversalAccessFromFileURLs={false}
          setSupportMultipleWindows={false}
        />
      </View>
    </AppModal>
  );
}

function Files({ work, view }: { work: string; view: CanonDocumentView }) {
  const addressOf = useFileAddress(work);
  const [reading, setReading] = useState<string | null>(null);
  const { document } = view;
  const pictures = document.pictures.length ? document.pictures : document.kind === 'image' && document.media ? [document.media] : [];
  const given = document.pages !== null && document.media ? addressOf(document.media) : null;
  const pdf = given?.toLowerCase().endsWith('.pdf') ? given : null;
  const absent = useAbsent(work, document);
  useLaunchStep('pdf', () => setReading(pdf), pdf !== null);
  return (
    <View>
      {pictures.map((media) => {
        const uri = addressOf(media);
        return uri ? <Image key={media} testID="material-picture" accessibilityLabel={document.title} source={{ uri }} resizeMode="contain" style={{ width: '100%', aspectRatio: 1.4, marginTop: 10 }} /> : null;
      })}
      {absent ? <Elsewhere title={document.title} /> : null}
      {pdf ? <Btn wide variant="secondary" label={words.openPage} onPress={() => setReading(pdf)} testID="material-open-pdf" style={{ marginTop: 10 }} /> : null}
      {reading ? <Pdf address={reading} title={document.title} onClose={() => setReading(null)} /> : null}
    </View>
  );
}

/** A kept web page: opened where it lives, or kept again as it is today. */
function Kept({ work, id }: { work: string; id: string }) {
  const p = usePalette();
  const { space, reload } = useSpace();
  const [offline, setOffline] = useState(false);
  // The engine answers only an address of the public web, by the rule of the Mac; anything else goes nowhere.
  const open = () => {
    try {
      const address = space?.materialAddress(work, id);
      if (address) void Linking.openURL(address).catch(() => gaveUp('address-open'));
    } catch {
      return;
    }
  };
  const again = () => {
    setOffline(false);
    void space?.keepMaterialAgain(work, id).then(
      (kept) => (kept ? reload() : setOffline(true)),
      () => setOffline(true),
    );
  };
  return (
    <View style={{ marginTop: 8, gap: 8 }}>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{words.webKept}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        <Btn small variant="secondary" label={words.openPage} onPress={open} testID="material-open-page" />
        <Btn small variant="quiet" label={words.keepAgain} onPress={again} testID="material-keep-again" />
      </View>
      {offline ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{words.offline}</Text> : null}
    </View>
  );
}

function Line({ line, chosen, found, first, onLine }: { line: CanonLineView; chosen: boolean; found: boolean; first: boolean; onLine: (line: CanonLineView, at: Spot) => void }) {
  const p = usePalette();
  const brought = useBrought(found);
  return (
    <Pressable
      ref={brought}
      testID={`line-${line.id}`}
      accessibilityRole="button"
      accessibilityState={{ selected: chosen }}
      onPress={(event) => onLine(line, { x: event.nativeEvent?.pageX ?? 0, y: event.nativeEvent?.pageY ?? 0 })}
      style={{ minHeight: 44, paddingVertical: 10, paddingHorizontal: 16, backgroundColor: chosen ? p.mossWash : 'transparent' }}
    >
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      {line.speaker || line.time ? (
        <View style={{ flexDirection: 'row', justifyContent: 'space-between', gap: 8 }}>
          <Text style={{ flexShrink: 1, fontSize: 13, lineHeight: 18, fontWeight: '600', color: p.ink2 }}>{line.speaker}</Text>
          <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{line.time}</Text>
        </View>
      ) : null}
      <Text style={{ fontSize: 17, lineHeight: 23, color: p.ink }}>{line.text}</Text>
    </Pressable>
  );
}

/** The lines of a thing, those of a scene in one card under its title. */
function Lines({ view, chosen, found, onLine }: { view: CanonDocumentView; chosen: string | null; found: string | null; onLine: (line: CanonLineView, at: Spot) => void }) {
  const p = usePalette();
  const scenes: { scene: number | null; lines: CanonLineView[] }[] = [];
  for (const line of view.lines) {
    const last = scenes[scenes.length - 1];
    if (last && last.scene === line.scene) last.lines.push(line);
    else scenes.push({ scene: line.scene, lines: [line] });
  }
  return (
    <View testID="material-lines" style={{ marginTop: 10, gap: 10 }}>
      {scenes.map(({ scene, lines }) => {
        const heading = scene === null ? undefined : view.scenes[scene]?.title;
        return (
          <View key={lines[0]!.id}>
            {heading ? <Sec>{heading}</Sec> : null}
            <View style={{ backgroundColor: p.raised, borderRadius: 12, overflow: 'hidden' }}>
              {lines.map((line, at) => <Line key={line.id} line={line} first={at === 0} chosen={line.id === chosen} found={line.id === found} onLine={onLine} />)}
            </View>
          </View>
        );
      })}
    </View>
  );
}

/** A thing read. The iPhone's bar says its name; the iPad, beside the list, says it here. `found` is the line a search took her to. */
export function Reader({ work, view, titled, chosen, found, onLine }: { work: string; view: CanonDocumentView; titled: boolean; chosen: string | null; found: string | null; onLine: (line: CanonLineView, at: Spot) => void }) {
  const p = usePalette();
  const { document } = view;
  return (
    <View testID="material-reader">
      {titled ? <Text accessibilityRole="header" style={{ fontSize: 22, lineHeight: 28, fontFamily: 'Newsreader', color: p.ink }}>{document.title}</Text> : null}
      <Text style={{ marginTop: 2, marginHorizontal: 4, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{thingHeader(view)}</Text>
      {document.kind === 'web' ? <Kept work={work} id={document.id} /> : null}
      <Files work={work} view={view} />
      <Lines view={view} chosen={chosen} found={found} onLine={onLine} />
      <Foot>{words.footer}</Foot>
    </View>
  );
}

/** «Dónde la usas». «Quitar» is in the bar's «⋯». */
export function UsedIn({ work, uses }: { work: string; uses: readonly MaterialUse[] }) {
  const open = (use: MaterialUse) => {
    if (use.root) router.push({ pathname: '/raiz', params: { work, root: use.id } });
    else router.push({ pathname: '/escribir', params: { work, part: use.id, title: use.title } });
  };
  if (!uses.length) return null;
  return (
    <View testID="material-used">
      <Sec>{words.usedIn}</Sec>
      <Group>
        {uses.map((use) => (
          <Row key={use.id} icon={use.root ? 'trees' : 'feather'} title={use.title} meta={usedWords(use.quotes, use.facts)} onPress={() => open(use)} testID={`use-${use.id}`} />
        ))}
      </Group>
    </View>
  );
}
