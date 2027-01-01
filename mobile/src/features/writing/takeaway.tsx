// What she takes with her when she publishes: the HTML and the PDF, and the header image, which goes in neither.
import { useState } from 'react';
import { Image, Text, View } from 'react-native';
import { es } from '@ui/copy/es';
import { outputsOutcome, type OutputsResult } from '@ui/rules/publishing/outputs';
import type { NamedBranch } from '@ui/rules/phrases';

import { problemWords } from './cover-model';
import { fileUri } from '../../platform/file-names';
import { headerImage } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { Note } from './cover';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { WaitButton } from '../../ui/waits';
import type { CoverController } from './use-cover';
import type { OutputsController } from '../publishing/use-outputs';

const HEADER_KEEP = es.statusBar.saved;

/** What came of the files: the ink line of a notice, the note with its second try, or one line. */
function Said({ branch, result, retry }: { branch: NamedBranch; result: OutputsResult; retry: () => void }) {
  const p = usePalette();
  const outcome = outputsOutcome(branch, result);
  if (outcome.kind === 'saved') {
    return (
      <View testID="outputs-saved" accessibilityLiveRegion="polite" accessibilityRole="alert" style={{ alignSelf: 'center', minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 10, marginTop: 4, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.ink }}>
        <Icon name="check" size={16} color={p.paper} />
        <Text style={{ fontSize: 15, color: p.paper }}>{es.outputs.done}</Text>
      </View>
    );
  }
  if (outcome.kind === 'failed') return <Note testID="outputs-failed" text={outcome.text} actions={[{ label: es.outputs.retry, run: retry, testID: 'outputs-retry' }]} />;
  return (
    <Text testID="outputs-line" accessibilityLiveRegion="polite" style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
      {outcome.text}
    </Text>
  );
}

/** The image's line: a small copy of it, what to do with it, and the way to Fotos. */
function ImageLine({ cover, file }: { cover: CoverController; file: string }) {
  const p = usePalette();
  const [trouble, setTrouble] = useState<string | null>(null);
  const keep = async (): Promise<Outcome> => {
    setTrouble(null);
    const out = await cover.keep();
    if (out === 'done') return { done: HEADER_KEEP };
    setTrouble(problemWords(out === 'denied' ? 'photosDenied' : 'save', cover.device));
    return undefined;
  };
  return (
    <View testID="publish-image" style={{ flexDirection: 'row', gap: 12, padding: 16, borderTopWidth: 1, borderTopColor: p.line }}>
      <Image testID="publish-thumbnail" source={{ uri: fileUri(file) }} resizeMode="cover" style={{ width: 84, height: 44, borderRadius: 6 }} />
      <View style={{ flex: 1, alignItems: 'flex-start' }}>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink }}>{es.cover.publishLine}</Text>
        <View style={{ marginLeft: -14, marginTop: 4 }}>
          <WaitButton small variant="quiet" label={headerImage.keep} doing={headerImage.keep} work={keep} testID="publish-keep" />
        </View>
        {trouble ? (
          <Text testID="publish-keep-trouble" accessibilityLiveRegion="polite" style={{ fontSize: 14, lineHeight: 20, color: p.ink2 }}>
            {trouble}
          </Text>
        ) : null}
      </View>
    </View>
  );
}

export function Takeaway({ branch, outputs, cover }: { branch: NamedBranch; outputs: OutputsController; cover: CoverController }) {
  const p = usePalette();
  const file = cover.held.cover && !cover.missing ? cover.held.file : null;
  const save = async (): Promise<Outcome> => {
    await outputs.save();
    return undefined;
  };
  return (
    <View testID="publish-takeaway" style={{ marginTop: 14, borderRadius: 12, backgroundColor: p.raised, boxShadow: `0 0 0 1px ${p.line}` }}>
      <View style={{ padding: 16, paddingBottom: 8, gap: 4 }}>
        <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.outputs.hint}</Text>
        <View style={{ alignItems: 'flex-start', marginLeft: -14 }}>
          <WaitButton small variant="quiet" label={es.outputs.button} doing={es.outputs.button} work={save} testID="publish-outputs" />
        </View>
        {outputs.result === null ? null : <Said branch={branch} result={outputs.result} retry={() => void outputs.retry()} />}
      </View>
      {file ? <ImageLine cover={cover} file={file} /> : null}
    </View>
  );
}
