// The old notes about who knows what, under the views as on the Mac: each says who it is about and until when it holds, and
// «Quitar» takes its file out after asking, with a copy left in the versions.
import { useState } from 'react';
import { Text, View } from 'react-native';
import type { NotebookEntry } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';

import { usePalette } from '../../../theme/palette';
import { Btn, Foot, Group, Sec, prose } from '../../../ui/kit';
import { Dialog } from '../../../ui/sheet';
import { Link } from './bits';

const copy = es.whoKnows;

/** What the Mac says under a note's title. */
function aboutLine(note: NotebookEntry): string {
  return [note.who ? fill(copy.noteWho, { who: note.who }) : null, note.until ? fill(copy.noteUntil, { until: note.until }) : null]
    .filter(Boolean)
    .join(' · ');
}

function NoteRow({ note, onRemove, separator }: { note: NotebookEntry; onRemove: () => void; separator?: number }) {
  const p = usePalette();
  const [open, setOpen] = useState(false);
  const line = aboutLine(note);
  return (
    <View testID={`note-${note.id}`} style={{ paddingHorizontal: 16, paddingVertical: 10 }}>
      {separator === undefined ? null : <View style={{ position: 'absolute', top: 0, left: separator, right: 0, height: 1, backgroundColor: p.line }} />}
      <Text style={{ fontSize: 16, color: p.ink }}>{note.title}</Text>
      {line ? <Text style={{ fontSize: 13, color: p.ink3 }}>{line}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', columnGap: 20 }}>
        {note.phrases.length ? <Link label={copy.retiredPhrases} onPress={() => setOpen(!open)} testID={`phrases-${note.id}`} /> : null}
        {note.legacy ? null : <Link label={copy.noteRemove} onPress={onRemove} testID={`remove-${note.id}`} />}
      </View>
      {open ? (
        <View>
          {note.phrases.map((phrase, index) => (
            <Text key={index} style={{ fontSize: 14, lineHeight: 20, color: p.ink }}>{phrase}</Text>
          ))}
          <Text style={{ marginTop: 4, fontSize: 13, color: p.ink3 }}>{es.notebook.entry.phrasesHelp}</Text>
        </View>
      ) : null}
    </View>
  );
}

/** «¿Quitar «…»?», in the Mac's words. */
function Question({ note, failed, onKept, onConfirmed }: { note: NotebookEntry; failed: boolean; onKept: () => void; onConfirmed: () => void }) {
  const p = usePalette();
  return (
    <Dialog onClose={onKept} testID="old-note-question">
      <Text accessibilityRole="header" style={[prose(), { fontSize: 21, lineHeight: 28, color: p.ink }]}>{fill(copy.noteRemoveTitle, { title: note.title })}</Text>
      <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.noteRemoveBody}</Text>
      {failed ? <Text accessibilityLiveRegion="polite" style={{ marginTop: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{copy.noteRemoveFailed}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'flex-end', gap: 8, marginTop: 16 }}>
        <Btn small variant="secondary" label={copy.noteRemoveCancel} onPress={onKept} testID="old-note-keep" style={{ minHeight: 44 }} />
        <Btn small label={copy.noteRemoveConfirm} onPress={onConfirmed} testID="old-note-remove" style={{ minHeight: 44 }} />
      </View>
    </Dialog>
  );
}

export function OldNotes({ notes, onRemove }: { notes: readonly NotebookEntry[]; onRemove: (note: NotebookEntry) => boolean }) {
  const [asked, setAsked] = useState<{ note: NotebookEntry; failed: boolean } | null>(null);
  if (!notes.length) return null;
  const confirm = () => {
    if (asked) setAsked(onRemove(asked.note) ? null : { note: asked.note, failed: true });
  };
  return (
    <View testID="knowledge-notes">
      <Sec>{copy.notesTitle}</Sec>
      <Group>
        {notes.map((note) => (
          <NoteRow key={note.id} note={note} onRemove={() => setAsked({ note, failed: false })} />
        ))}
      </Group>
      <Foot>{copy.notesHelp}</Foot>
      {asked ? <Question note={asked.note} failed={asked.failed} onKept={() => setAsked(null)} onConfirmed={confirm} /> : null}
    </View>
  );
}
