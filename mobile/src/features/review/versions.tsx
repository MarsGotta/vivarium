// The body of «Ver versiones», in the sheet of the iPhone or the column of the iPad: the list, or one version to be read.
import { es } from '@ui/copy/es';
import { NOW } from '@ui/rules/writing/versions';
import { useMemo } from 'react';
import { Text, View } from 'react-native';

import { EditorView } from '../../editor/EditorView';
import { usePalette, useScheme } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Foot, Group, Row } from '../../ui/kit';
import type { Read, VersionsController } from './use-versions';

const copy = es.versions;

function VersionRead({ read, ctl, verse }: { read: Read; ctl: VersionsController; verse: boolean }) {
  const p = usePalette();
  const scheme = useScheme();
  const shown = useMemo(() => read.blocks && { key: read.id, blocks: read.blocks, verse }, [read, verse]);
  return (
    <View testID="version-read" style={{ flexGrow: 1 }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginBottom: 8 }}>
        <Icon name="history" size={16} color={p.ink3} />
        <Text style={{ flex: 1, fontSize: 13, lineHeight: 18, color: p.ink3 }}>
          <Text style={{ fontWeight: '600', color: p.ink }}>{read.name}</Text>
          {` · ${copy.readOnly}`}
        </Text>
      </View>
      {shown ? (
        <View style={{ flexGrow: 1, minHeight: 320, borderRadius: 12, overflow: 'hidden', backgroundColor: p.paper }}>
          <EditorView testID="version-text" shown={shown} scheme={scheme} backgroundColor={p.paper} editable={false} />
        </View>
      ) : null}
      <Foot style={{ marginHorizontal: 2, marginTop: 8 }}>{read.issue ? copy[read.issue] : copy.note}</Foot>
      <Btn wide label={copy.restore} disabled={ctl.busy || !read.blocks} onPress={() => void ctl.recover()} testID="version-restore" style={{ marginTop: 12 }} />
      <Btn wide variant="quiet" label={copy.back} onPress={ctl.back} testID="version-back" style={{ marginTop: 4 }} />
    </View>
  );
}

export function VersionsBody({ ctl, verse }: { ctl: VersionsController; verse: boolean }) {
  const { versions, read } = ctl;
  if (read) return <VersionRead read={read} ctl={ctl} verse={verse} />;
  if (versions === 'failed') return <Foot>{copy.unreadableList}</Foot>;
  if (!versions) return null;
  return (
    <View testID="versions">
      <Foot style={{ marginHorizontal: 4, marginTop: 0, marginBottom: 10 }}>{copy.hint}</Foot>
      <Group ring>
        {versions.rows.map((row, at) => (
          <Row key={row.id} title={row.primary} detail={row.secondary || undefined} current={row.id === NOW} onPress={() => ctl.choose(row.id)} testID={`version-${at}`} />
        ))}
      </Group>
    </View>
  );
}
