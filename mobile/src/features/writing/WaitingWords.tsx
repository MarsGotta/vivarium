// The notice of what she wrote and no file has yet: the words of a part, the text of a root or of her voice, and a note another
// program changed. They wait on the device and she may be on any other screen: opening their page saves them, or asks her what to
// do with them there. The text of a root or of a trait that is no longer there has no page, and is read, copied or let go here.
import { router, useGlobalSearchParams, useSegments } from 'expo-router';
import { useState } from 'react';
import { Clipboard, ScrollView, Text, View } from 'react-native';
import type { VoiceView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { markdownLine } from '@ui/rules/markdown';
import { notes } from '@ui/copy/notes';
import { shownBlocks } from '@ui/rules/writing/blocks';

import { useHeldNotes, type HeldNote } from '../../space/held-notes';
import { dropText, useHeldTexts, type HeldText } from '../../space/held-root-text';
import { dropField, useHeldFields, type HeldField } from '../../space/held-voice';
import { useHeldWords, type HeldWords } from '../../space/held-words';
import { attempt, readRoot } from '../../space/roots-reads';
import { openNote, openPart, openRoot } from '../../space/routes';
import { useSpace } from '../../space/space-context';
import { waiting as words } from '../../copy/copy';
import { isOf } from '../../platform/held';
import { usePalette } from '../../theme/palette';
import { FootName, FootNotice, FootRow } from '../../ui/foot';
import { Btn } from '../../ui/kit';
import { useNames } from '../phone/ConflictSheet';
import { fieldOf, parseVoice } from '../voice/voice-model';

/** One text that waits: which it is, the page that says so by itself, and how she goes to it. */
interface Waiting {
  readonly key: string;
  readonly page: string;
  readonly id: string;
  readonly name: string;
  readonly icon: string;
  readonly open: () => void;
  /** The text of what is no longer there: said here, with what takes it off the device. */
  readonly gone?: Gone;
}

interface Gone {
  readonly state: string;
  readonly text: string;
  readonly discard: () => void;
}

function partWaiting(one: HeldWords, label: string | undefined): Waiting {
  const page = `${one.work}/${one.part}`;
  const name = label ?? one.as.label;
  return { key: page, page, id: one.part, name, icon: 'file-text', open: () => openPart(one.work, one.part, name) };
}

function rootWaiting(one: HeldText, name: string): Waiting {
  const page = `${one.work}/${one.root}`;
  return { key: page, page, id: one.root, name, icon: 'network', open: () => openRoot(one.work, one.root) };
}

function goneWaiting(one: HeldText): Waiting {
  const key = `${one.work}/${one.root}`;
  const name = one.root.slice(one.root.lastIndexOf('/') + 1).replace(/\.md$/, '');
  const text = shownBlocks(one.blocks).map((block) => block.text).join('\n\n');
  return { key, page: key, id: one.root, name, icon: 'network', open: () => undefined, gone: { state: words.gone, text, discard: () => dropText(one) } };
}

function noteWaiting(one: HeldNote, choose: (work: string) => void): Waiting {
  const id = one.id ?? one.key;
  const open = () => {
    choose(one.work);
    openNote(one.work, id);
  };
  return { key: `${one.work}/${id}`, page: 'notas', id, name: one.title || notes.untitled, icon: 'sticky-note', open };
}

function goneField(one: HeldField, trait: string | null): Waiting {
  const key = `voz/${one.field}`;
  const name = trait === null ? es.voice.declaredTitle : markdownLine(trait).replace(/\.$/, '');
  return { key, page: key, id: one.field, name, icon: 'feather', open: () => undefined, gone: { state: words.goneField, text: one.text, discard: () => dropField(one) } };
}

/** Every field of her voice is on the one page. */
const VOICE: Waiting = { key: 'voz', page: 'voz', id: 'voice', name: es.unsaved.where.voice, icon: 'feather', open: () => router.push('/voz') };

/** The texts of her voice that wait: its page for those that have a field there, and each of the others by itself. */
function voiceWaiting(fields: readonly HeldField[], view: VoiceView | null): Waiting[] {
  // A voice that cannot be read now says nothing of what it has.
  const placed = fields.map((one) => ({ one, ...(view && !view.blocked ? fieldOf(view, one.field) : { trait: null, there: true }) }));
  return [...(placed.some((field) => field.there) ? [VOICE] : []), ...placed.filter((field) => !field.there).map((field) => goneField(field.one, field.trait))];
}

function useWaiting(): Waiting[] {
  const { space, choose } = useSpace();
  const names = useNames();
  const parts = useHeldWords();
  const texts = useHeldTexts();
  const notesHeld = useHeldNotes();
  const held = useHeldFields();
  const mine = space?.linkedSpace?.() ?? null;
  const roots = texts.filter((one) => space && isOf(one, mine)).map((one) => {
    const name = attempt(() => readRoot(space!, one.work, one.root).summary.name);
    return name === null ? goneWaiting(one) : rootWaiting(one, name);
  });
  const fields = held.filter((one) => space && isOf(one, mine));
  const voice = fields.length === 0 ? null : attempt(() => parseVoice(space!.voice()));
  return [
    ...parts.filter((one) => isOf(one, mine)).map((one) => partWaiting(one, names.partLabel(one.work, one.part))),
    ...roots,
    ...voiceWaiting(fields, voice),
    ...notesHeld.filter((one) => one.state === 'conflict' && isOf(one, mine)).map((one) => noteWaiting(one, choose)),
  ];
}

/** The page on the screen, as what waits names it. */
function usePageShown(): string {
  const segments = useSegments();
  const route = useGlobalSearchParams<{ work?: string; part?: string; root?: string }>();
  const segment = segments[segments.length - 1];
  if (segment === 'notas' || segment === 'voz') return segment;
  const file = segment === 'escribir' ? route.part : segment === 'raiz' ? route.root : undefined;
  return file ? `${route.work ?? ''}/${file}` : '';
}

function GoneText({ id, icon, name, gone }: { id: string; icon: string; name: string; gone: Gone }) {
  const p = usePalette();
  const [copied, setCopied] = useState(false);
  const [asked, setAsked] = useState(false);
  const copy = () => {
    Clipboard.setString(gone.text);
    setCopied(true);
  };
  return (
    <View testID={`waiting-${id}`} style={{ gap: 8, paddingHorizontal: 16, paddingVertical: 10, borderTopWidth: 1, borderTopColor: p.line }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
        <FootName icon={icon} name={name} state={gone.state} />
      </View>
      <ScrollView style={{ maxHeight: 96 }}>
        <Text selectable style={{ fontSize: 14, lineHeight: 19, color: p.ink }}>{gone.text}</Text>
      </ScrollView>
      {asked ? <Text accessibilityLiveRegion="polite" style={{ fontSize: 14, lineHeight: 19, color: p.ink2 }}>{words.discardAsk}</Text> : null}
      <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 8 }}>
        {asked ? (
          <>
            <Btn small variant="danger" label={words.discard} onPress={gone.discard} testID={`gone-discard-${id}`} />
            <Btn small variant="secondary" label={notes.cancel} onPress={() => setAsked(false)} testID={`gone-keep-${id}`} />
          </>
        ) : (
          <>
            <Btn small variant="secondary" label={copied ? words.copied : words.copy} onPress={copy} testID={`gone-copy-${id}`} />
            <Btn small variant="quiet" label={words.discard} onPress={() => setAsked(true)} testID={`gone-discard-${id}`} />
          </>
        )}
      </View>
    </View>
  );
}

export function WaitingWords() {
  const all = useWaiting();
  const here = usePageShown();
  const [closed, setClosed] = useState<readonly Waiting[]>([]);
  // Once she has been in its page again, what still waits is said again.
  if (closed.some((one) => one.page === here)) setClosed(closed.filter((one) => one.page !== here));

  const waiting = all.filter((one) => one.page !== here && !closed.some((other) => other.key === one.key));
  if (waiting.length === 0) return null;
  return (
    <FootNotice
      testID="waiting-words"
      region={words.region}
      title={words.title}
      body={waiting.every((one) => one.gone) ? words.kept : words.body}
      close={es.outsideFiles.close}
      onClose={() => setClosed([...closed, ...waiting])}
    >
      {waiting.map(({ key, id, name, icon, open, gone }) =>
        gone ? <GoneText key={key} id={id} icon={icon} name={name} gone={gone} /> : <FootRow key={key} testID={`waiting-${id}`} icon={icon} name={name} onPress={open} />,
      )}
    </FootNotice>
  );
}
