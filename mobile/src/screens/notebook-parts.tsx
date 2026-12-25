// What Decisiones and Revisiones share (P16): reading the notebook, doing something to an entry over the revision the page read,
// with its «Deshacer», and the field where something is written in place.
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { MarkedEntry, Notebook, NotebookEntry, RetiredPlace } from '@engine/bindings';

import { ask, type Answered, type Outcome } from '../lib/board';
import { useRead } from '../lib/use-read';
import { useWork } from '../lib/use-work';
import { usePalette } from '../theme/palette';
import { useNotice } from '../ui/board';
import { Btn, prose } from '../ui/kit';

export function useNotebook() {
  const { space, work, view } = useWork();
  const read = useRead<{ book: Notebook; retired: RetiredPlace[] }>(
    space && work ? () => ({ book: JSON.parse(space.notebook(work.id)) as Notebook, retired: JSON.parse(space.retiredEverywhere(work.id)) as RetiredPlace[] }) : null,
    [space, work?.id],
  );
  const { notice, say, hush } = useNotice();

  /** Puts back what the last action changed; when the file changed since, says so and writes nothing. */
  const takeBack = (token: string) => {
    if (!space || !work) return;
    if (!ask(() => space.takeBack(work.id, token)).ok) say({ text: es.notebook.pages.changedSince });
    read.reload();
  };

  /** Does one thing to the notebook and says it, with the way back when there is one; says why when it could not. */
  const act = (done: string, write: (workId: string) => Answered): MarkedEntry | null => {
    if (!work) return null;
    const outcome: Outcome<MarkedEntry> = ask<MarkedEntry>(() => write(work.id));
    read.reload();
    if (!outcome.ok) {
      say({ text: outcome.stale ? es.notebook.entry.conflict : es.notebook.pages.failed });
      return null;
    }
    const token = outcome.value.undo.undo;
    say(token ? { text: done, action: es.notebook.pages.undo, act: () => takeBack(token) } : { text: done });
    return outcome.value;
  };

  /** The entries of one kind, newest first as the engine gives them. */
  const entries = (kind: string): readonly NotebookEntry[] => read.value?.book.sections.find((section) => section.kind === kind)?.entries ?? [];

  return { space, work, view, read, entries, act, notice, say, hush };
}

/** A field written where it stands, with «Guardar» and «Cancelar». The words are the caller's, held while she is away. */
export function InPlace({
  testID,
  label,
  placeholder,
  value,
  onChange,
  onSave,
  onCancel,
  save,
  hint,
}: {
  testID: string;
  label: string;
  placeholder: string;
  value: string;
  onChange: (text: string) => void;
  /** Whether it was taken. */
  onSave: () => boolean;
  onCancel: () => void;
  save: string;
  hint?: string;
}) {
  const p = usePalette();
  const [failed, setFailed] = useState(false);
  return (
    <View style={{ gap: 8 }}>
      <TextInput
        testID={`${testID}-title`}
        accessibilityLabel={label}
        placeholder={placeholder}
        placeholderTextColor={p.ink3}
        value={value}
        onChangeText={onChange}
        multiline
        autoFocus
        style={[prose(false), { minHeight: 66, padding: 10, borderRadius: 10, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised, fontSize: 16, lineHeight: 23, color: p.ink, textAlignVertical: 'top' }]}
      />
      {failed ? <Text accessibilityRole="alert" style={{ fontSize: 13, color: p.ink }}>{es.notebook.pages.failed}</Text> : null}
      <View style={{ flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 10 }}>
        <Btn small variant="secondary" label={save} disabled={value.trim() === ''} onPress={() => setFailed(!onSave())} testID={`${testID}-create`} />
        <Btn small variant="quiet" label={es.notebook.pages.cancel} onPress={onCancel} testID={`${testID}-cancel`} />
        {hint ? <Text style={{ flexShrink: 1, fontSize: 13, color: p.ink3 }}>{hint}</Text> : null}
      </View>
    </View>
  );
}
