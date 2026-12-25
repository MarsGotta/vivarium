// Notas: loose ideas and the conversations of the chat she has kept, newest first. One opens where it is, to be read or changed;
// a new one starts with its name and is written below. No board draws it: it follows Decisiones and Revisiones.
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { NotebookEntry } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { partName } from '@ui/rules/notebook-lines';

import { ask } from '../lib/board';
import { useHeldText } from '../lib/held-text';
import { dayMonth, noteBlocks } from '../model/cuaderno';
import { notebook, notesCopy } from '../model/notebook-copy';
import { usePalette } from '../theme/palette';
import { NoticeBar, TextAction } from '../ui/board';
import { Group, prose } from '../ui/kit';
import { Page, Quiet } from '../ui/page';
import { DecisionsGaps } from '../ui/skeletons';
import { InPlace, useNotebook } from './notebook-parts';
import { Found, inEntries, inEntry, useFoundEntry } from '../search/found';

type Notes = ReturnType<typeof useNotebook>;

/** What the note says; the lines it quotes stand apart, as the questions of a conversation do. */
function Said({ id, text }: { id: string; text: string }) {
  const p = usePalette();
  return (
    <View style={{ gap: 10, marginTop: 6 }}>
      {noteBlocks(text).map((block, at) =>
        block.quoted ? (
          <View key={at} style={{ paddingLeft: 12, borderLeftWidth: 2, borderLeftColor: p.line2 }}>
            <Text style={{ fontSize: 15, lineHeight: 21, color: p.ink3 }}>
              <Found text={block.text} here={inEntry(id)} />
            </Text>
          </View>
        ) : (
          <Text key={at} style={[prose(false), { fontSize: 16, lineHeight: 23, color: p.ink }]}>
            <Found text={block.text} here={inEntry(id)} />
          </Text>
        ),
      )}
    </View>
  );
}

/** The note's text, read, or written where it stands. */
function Body({ notes, entry, starts }: { notes: Notes; entry: NotebookEntry; starts: boolean }) {
  const [text, setText] = useHeldText(`note:${entry.id}`);
  const [editing, setEditing] = useState(starts || text !== '');
  const begin = () => {
    setText(entry.text);
    setEditing(true);
  };
  const leave = () => {
    setText('');
    setEditing(false);
  };
  const save = () => {
    if (text !== entry.text) {
      const saved = notes.act(es.notebook.pages.savedNote, (work) => notes.space!.editNotebookEntry(work, entry.id, entry.revision, JSON.stringify({ text: text.trim() })));
      if (!saved) return false;
    }
    leave();
    return true;
  };
  if (editing) return <InPlace testID="note-text" label={es.notebook.entry.text} placeholder={es.notebook.entry.text} value={text} onChange={setText} onSave={save} onCancel={leave} save={es.notebook.pages.save} />;
  return (
    <>
      <Said id={entry.id} text={entry.text} />
      <TextAction label={es.notebook.pages.edit} testID={`edit-${entry.id}`} onPress={begin} />
    </>
  );
}

function Note({ notes, entry, first, open, starts, onToggle }: { notes: Notes; entry: NotebookEntry; first: boolean; open: boolean; starts: boolean; onToggle: () => void }) {
  const p = usePalette();
  const nodes = notes.view?.nodes ?? [];
  const about = nodes.find((node) => node.id === entry.about);
  const meta = [dayMonth(entry.date), about ? partName(about, nodes) : entry.aboutName].filter(Boolean).join(' · ');
  return (
    <View style={{ paddingVertical: 14, paddingHorizontal: 16 }}>
      {first ? null : <View style={{ position: 'absolute', top: 0, left: 16, right: 0, height: 1, backgroundColor: p.line }} />}
      <Pressable testID={`note-${entry.id}`} accessibilityRole="button" accessibilityState={{ expanded: open }} onPress={onToggle} style={{ minHeight: 44 }}>
        <Text style={{ fontSize: 16, lineHeight: 22, fontWeight: '600', color: p.ink }}>
          <Found text={entry.title} here={inEntry(entry.id)} />
        </Text>
        {meta ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{meta}</Text> : null}
      </Pressable>
      {open ? <Body notes={notes} entry={entry} starts={starts} /> : null}
    </View>
  );
}

/** The name of a new note, which is all it needs to be one. */
function NewNote({ notes, onMade, onClose }: { notes: Notes; onMade: (id: string) => void; onClose: () => void }) {
  const { space, work } = notes;
  const [title, setTitle] = useHeldText(`new-note:${work?.id ?? ''}`);
  const leave = () => {
    setTitle('');
    onClose();
  };
  const save = () => {
    if (!space || !work) return false;
    const made = ask<NotebookEntry>(() => space.createNote(work.id, 'note', title.trim(), undefined));
    if (!made.ok) return false;
    notes.read.reload();
    leave();
    onMade(made.value.id);
    return true;
  };
  return (
    <View style={{ marginBottom: 12 }}>
      <InPlace testID="new-note" label={es.notebook.newTitle} placeholder={es.notebook.newTitle} value={title} onChange={setTitle} onSave={save} onCancel={leave} save={es.notebook.create} />
    </View>
  );
}

export function LooseNotes() {
  const notes = useNotebook();
  const [writing, setWriting] = useState(false);
  // A link may name the note that is open.
  const linked = useLocalSearchParams<{ entry?: string }>().entry;
  const [open, setOpen] = useState<string | null>(linked ?? null);
  // The one just made opens ready to be written in, for as long as it says nothing.
  const [made, setMade] = useState<string | null>(null);
  const { read } = notes;
  const entries = notes.entries('note');
  useFoundEntry('note', setOpen);
  const begun = (id: string) => {
    setMade(id);
    setOpen(id);
  };
  return (
    <Page
      testID="notes"
      searched={inEntries('note')}
      title={notebook.notes}
      back={{ label: notebook.back, onPress: () => router.navigate('/cuaderno') }}
      actions={[{ label: notesCopy.new, icon: 'plus', onPress: () => setWriting(true), testID: 'write-note' }]}
      max={680}
      over={<NoticeBar notice={notes.notice} onDone={notes.hush} />}
    >
      {read.value ? (
        <>
          {writing ? <NewNote key={notes.work?.id} notes={notes} onMade={begun} onClose={() => setWriting(false)} /> : null}
          {entries.length > 0 ? (
            <Group>
              {entries.map((entry, at) => (
                <Note key={entry.id} notes={notes} entry={entry} first={at === 0} open={open === entry.id} starts={made === entry.id && entry.text === ''} onToggle={() => setOpen(open === entry.id ? null : entry.id)} />
              ))}
            </Group>
          ) : writing ? null : (
            <Quiet>{notesCopy.empty}</Quiet>
          )}
        </>
      ) : read.failed ? (
        <Quiet>{notebook.failed}</Quiet>
      ) : (
        <DecisionsGaps />
      )}
    </Page>
  );
}
