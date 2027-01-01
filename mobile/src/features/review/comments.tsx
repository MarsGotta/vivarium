// P8 «Comentarios y revisión»: the list of the part's comments as the board draws it. Each one has the chip of its label, the words it is
// about (the leaf in the text), what it says and what it proposes, and the actions the author may take: Aceptar writes the proposal
// over exactly those words, Rechazar and Resolver only close it. A reply or a note for the AI waits for the AI through the Mac.
import { useMemo, useState } from 'react';
import { Pressable, Text, TextInput, View } from 'react-native';
import { es } from '@ui/copy/es';
import type { CommentReason, RootCatalogue } from '@engine/bindings';

import { Pill } from '../../ui/pill';
import { Pov } from '../documents/chrome';
import { underHeadings } from './second-reading-model';
import { commentList, exactLine, type CommentRow } from './review';
import { ai as aiWords, review as words } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { usePalette } from '../../theme/palette';
import { Group, prose } from '../../ui/kit';
import { Icon } from '../../ui/Icon';
import { CardsGaps } from '../../ui/skeletons';
import { WaitButton } from '../../ui/waits';
import { useRing } from '../../ui/frame';
import { outcomeOf, type CommentsController } from './use-review';
import { type Quoted } from '../../editor/part-ports';
import { useHeldText } from '../../platform/held-text';

/** What the comments hand the chat: the words to send, whether she completes them first, and the words of the text they are about.
 * Answers whether they went; what did not is still hers. */
export type AskTheMac = (text: string, mode: 'send' | 'edit', quote: Quoted | null) => Promise<boolean>;

function Quote({ children }: { children: string }) {
  const p = usePalette();
  return (
    <View style={{ marginTop: 8, paddingLeft: 10, borderLeftWidth: 3, borderLeftColor: p.hilo[1] }}>
      <Text style={[prose(false), { fontSize: 15, lineHeight: 22, color: p.ink2 }]}>{children}</Text>
    </View>
  );
}

/** What a proposal takes away and what it puts there; one that only cuts is read inside its sentence. */
function Change({ row }: { row: CommentRow }) {
  const p = usePalette();
  const line = [prose(false), { fontSize: 15, lineHeight: 22 }];
  const struck = { color: p.ink3, textDecorationLine: 'line-through' as const };
  if (row.around) {
    return (
      <Text style={[line, { color: p.ink }]}>
        {row.around.before}
        <Text style={struck}>{row.quote}</Text>
        {row.around.after}
      </Text>
    );
  }
  return (
    <>
      <Text style={[line, struck]}>{row.quote}</Text>
      <Text style={[line, { marginTop: 2, color: p.mossInk, backgroundColor: p.mossTint }]}>{row.proposal}</Text>
    </>
  );
}

function Card({ row, first, ctl, rootName, onGo, onAsk }: { row: CommentRow; first: boolean; ctl: CommentsController; rootName: string | null; onGo: (() => void) | null; onAsk: AskTheMac }) {
  const p = usePalette();
  const [rejecting, setRejecting] = useState(false);
  const active = ctl.active === row.id;
  const busy = ctl.busy !== null;
  const trouble = ctl.trouble && ctl.trouble.id === row.id ? words.troubles[ctl.trouble.kind] : null;
  const decide = async (kind: 'accept' | 'resolve' | 'delete'): Promise<Outcome> => {
    if (kind !== 'accept') return outcomeOf(await ctl.perform({ kind, id: row.id }));
    // It is written over its words, which she may have moved since the list was read.
    const ranges = (await ctl.quoteOf(row.id))?.ranges ?? [];
    return outcomeOf(await ctl.perform({ kind, id: row.id, ranges, quote: row.quote, proposal: row.proposal ?? '' }));
  };
  const reject = async (reason: CommentReason | null): Promise<Outcome> => {
    const ended = await ctl.perform({ kind: 'reject', id: row.id, proposal: row.proposal, reason });
    if (ended === 'done') setRejecting(false);
    return outcomeOf(ended);
  };
  const ask = async (text: string, mode: 'send' | 'edit') => void (await onAsk(text, mode, await ctl.quoteOf(row.id)));
  const open = row.state === 'open';
  return (
    <Pressable
      testID={`comment-${row.id}`}
      accessibilityLabel={`${row.chip}, ${row.quote}`}
      onPress={() => ctl.select(active ? null : row.id)}
      style={{ paddingVertical: 14, paddingHorizontal: 16, borderTopWidth: first ? 0 : 1, borderTopColor: p.line, backgroundColor: active ? p.mossWash : 'transparent' }}
    >
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
        {row.chip ? <Pov name={row.chip} tone={row.tone} /> : null}
        {row.byline ? <Text style={{ fontSize: 13, color: p.ink3 }}>{row.byline}</Text> : null}
        {onGo && rootName ? (
          <Pressable accessibilityRole="link" accessibilityLabel={words.goTo(rootName)} onPress={onGo} hitSlop={10} style={{ marginLeft: 'auto' }}>
            <Text style={{ fontSize: 13, color: p.moss }}>{words.goTo(rootName)}</Text>
          </Pressable>
        ) : null}
      </View>
      {rejecting ? (
        <>
          <Text style={{ marginTop: 8, fontSize: 15, lineHeight: 21, fontWeight: '600', color: p.ink }}>{es.comments.rejectTitle}</Text>
          <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 10 }}>
            <WaitButton small label={es.comments.errorReason} doing={words.reject} variant="secondary" disabled={busy} work={() => reject('error')} testID="reject-error" />
            <WaitButton small label={es.comments.styleReason} doing={words.reject} variant="secondary" disabled={busy} work={() => reject('estilo')} testID="reject-style" />
            <WaitButton small label={es.comments.noReason} doing={words.reject} variant="quiet" disabled={busy} work={() => reject(null)} testID="reject-none" />
            <Pill label={es.comments.cancel} variant="quiet" onPress={() => setRejecting(false)} />
          </View>
        </>
      ) : (
        <>
          {row.proposal !== null ? (
            <View style={{ marginTop: 8 }}>
              <Change row={row} />
              {open ? (
                <Text testID={`comment-exact-${row.id}`} style={{ marginTop: 6, fontSize: 12, lineHeight: 17, color: p.ink3 }}>
                  {`${words.exact}: ${exactLine({ before: row.quote, after: row.proposal })}`}
                </Text>
              ) : null}
            </View>
          ) : (
            <Quote>{row.quote}</Quote>
          )}
          {open && row.rationale ? <Text style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink }}>{row.rationale}</Text> : null}
          {row.thread.map((message, index) => (
            <Text key={index} style={{ marginTop: 6, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
              <Text style={{ fontWeight: '600' }}>{message.who}</Text>
              {` ${message.text}`}
            </Text>
          ))}
          {trouble ? (
            <Text accessibilityLiveRegion="polite" style={{ marginTop: 8, fontSize: 13, color: p.ink3 }}>
              {trouble}
            </Text>
          ) : null}
          {open ? (
            <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginTop: 10 }}>
              {row.acceptable ? <WaitButton small label={words.accept} doing={words.accept} disabled={busy} work={() => decide('accept')} testID={`accept-${row.id}`} /> : null}
              {row.rejectable ? <Pill label={words.reject} variant="secondary" disabled={busy} onPress={() => setRejecting(true)} testID={`reject-${row.id}`} /> : null}
              {!row.acceptable ? <WaitButton small label={words.resolve} doing={words.resolve} variant="secondary" disabled={busy} work={() => decide('resolve')} testID={`resolve-${row.id}`} /> : null}
              {row.askable === 'reply' ? <Pill label={words.reply} variant="quiet" onPress={() => void ask(aiWords.entry.reply(row.quote, ''), 'edit')} testID={`reply-${row.id}`} /> : null}
              {row.askable === 'send' ? <Pill label={words.note.ask} variant="quiet" onPress={() => void ask(aiWords.entry.send(row.quote, row.rationale), 'send')} testID={`send-${row.id}`} /> : null}
              {row.own ? <WaitButton small label={words.delete} doing={words.delete} variant="quiet" disabled={busy} work={() => decide('delete')} testID={`delete-${row.id}`} /> : null}
            </View>
          ) : null}
        </>
      )}
    </Pressable>
  );
}

/** `.vm-draft`: the box the note is written in, dashed in moss, over what she selected. */
function Draft({ ctl, onAsk, hold }: { ctl: CommentsController; onAsk: AskTheMac; hold: string }) {
  const p = usePalette();
  const draft = ctl.draft;
  // Held outside the field: a window that changes width draws the comments again in the other layout, and what she has not kept yet goes
  // with her to the words she selects next.
  const [text, setText] = useHeldText(`comment:${hold}`);
  if (!draft) return null;
  const shown = draft.quote.length > 80 ? `${draft.quote.slice(0, 80)}…` : draft.quote;
  return (
    <View testID="comment-draft" style={{ marginBottom: 14, paddingHorizontal: 14, paddingTop: 12, paddingBottom: 12, borderRadius: 12, borderWidth: 1.5, borderStyle: 'dashed', borderColor: p.mossLine, backgroundColor: p.mossWash }}>
      <Text style={{ fontSize: 13, lineHeight: 19, color: p.ink2, marginBottom: 8 }}>
        <Text style={{ fontWeight: '600', color: p.mossInk }}>{words.note.title}</Text>
        {` «${shown}»`}
      </Text>
      <TextInput
        testID="comment-text"
        accessibilityLabel={words.note.placeholder}
        placeholder={words.note.placeholder}
        placeholderTextColor={p.ink3}
        value={text}
        onChangeText={setText}
        multiline
        autoFocus
        spellCheck={false}
        autoCorrect={false}
        style={{ minHeight: 64, paddingHorizontal: 12, paddingVertical: 10, borderRadius: 10, backgroundColor: p.raised, fontSize: 16, lineHeight: 22, color: p.ink, textAlignVertical: 'top' }}
      />
      <View style={{ flexDirection: 'row', gap: 6, marginTop: 10, flexWrap: 'wrap' }}>
        <WaitButton
          small
          label={words.note.keep}
          doing={es.waits.saving}
          disabled={!text.trim() || ctl.busy !== null}
          work={async () => {
            const kept = await ctl.keep(text);
            if (kept === 'done') setText('');
            return kept === 'stale' ? { failed: es.comments.staleNote } : outcomeOf(kept);
          }}
          testID="comment-keep"
        />
        <Pill
          label={words.note.cancel}
          variant="quiet"
          onPress={() => {
            setText('');
            ctl.setDraft(null);
          }}
          testID="comment-cancel"
        />
        <Pill
          label={words.note.ask}
          variant="quiet"
          disabled={!text.trim()}
          onPress={async () => {
            if (await onAsk(aiWords.entry.send(draft.quote, text), 'send', draft)) setText('');
          }}
          testID="comment-ask"
        />
      </View>
    </View>
  );
}

/** Before the comments are read, or when they could not be. */
function NoCards({ ctl }: { ctl: CommentsController }) {
  const p = usePalette();
  if (!ctl.unread) return <CardsGaps />;
  return (
    <View style={{ marginTop: 24, gap: 12, alignItems: 'center' }}>
      <Text style={{ textAlign: 'center', fontSize: 15, color: p.ink3 }}>{es.comments.unavailable}</Text>
      <WaitButton small variant="secondary" label={es.waits.retry} doing={es.waits.retry} work={ctl.load} testID="comments-retry" />
    </View>
  );
}

/** The sheet's list: open comments (or the resolved ones), the loose ones, and a word when there is nothing yet. */
export function CommentsBody({ ctl, catalogue, onRoot, onAsk, hold = '' }: { ctl: CommentsController; catalogue: RootCatalogue | null; onRoot: (rootId: string) => void; onAsk: AskTheMac; hold?: string }) {
  const p = usePalette();
  const ring = useRing();
  const [resolved, setResolved] = useState(false);
  const [showLoose, setShowLoose] = useState(false);
  const list = useMemo(() => commentList(ctl.cards, { resolved, readings: ctl.readings }), [ctl.cards, resolved, ctl.readings]);
  const nameOf = (path: string | null): string | null => {
    if (!path || !catalogue) return null;
    const root = catalogue.roots.find((item) => item.id === path);
    return root ? root.name : null;
  };
  return (
    <View testID="comments-body">
      <Draft ctl={ctl} onAsk={onAsk} hold={hold} />
      {list.hasResolved ? (
        <View accessibilityRole="tablist" style={{ flexDirection: 'row', gap: 6, marginBottom: 10 }}>
          <Pill label={es.comments.open} variant={resolved ? 'quiet' : 'secondary'} onPress={() => setResolved(false)} testID="state-open" />
          <Pill label={es.comments.resolved} variant={resolved ? 'secondary' : 'quiet'} onPress={() => setResolved(true)} testID="state-resolved" />
        </View>
      ) : null}
      {ctl.cards === null ? (
        <NoCards ctl={ctl} />
      ) : list.nothing && !ctl.draft ? (
        <View testID="comments-nothing" style={{ alignItems: 'center', paddingTop: 28, paddingHorizontal: 12 }}>
          <Icon name="message-square-text" size={28} color={p.ink3} />
          <Text style={{ marginTop: 10, fontSize: 17, fontWeight: '600', color: p.ink }}>{es.comments.emptyTitle}</Text>
          <Text style={{ marginTop: 6, fontSize: 15, lineHeight: 21, textAlign: 'center', color: p.ink2 }}>{es.comments.emptyBody}</Text>
        </View>
      ) : (
        <>
          {list.noneOpen ? (
            <Text testID="comments-none-open" style={{ marginVertical: 8, marginHorizontal: 4, fontSize: 15, lineHeight: 21, color: p.ink2 }}>{es.comments.noneOpen}</Text>
          ) : null}
          {underHeadings(list.rows, resolved ? [] : ctl.cards, Math.floor(Date.now() / 1000)).map((group) => (
            <View key={group.heading ?? ''}>
              {group.heading ? <Text accessibilityRole="header" style={{ marginTop: 4, marginBottom: 6, fontSize: 13, color: p.ink3 }}>{group.heading}</Text> : null}
              <Group ring={ring}>
                {group.rows.map((row, index) => (
                  <Card key={row.id} row={row} first={index === 0} ctl={ctl} rootName={nameOf(row.root)} onGo={row.root ? () => onRoot(row.root as string) : null} onAsk={onAsk} />
                ))}
              </Group>
            </View>
          ))}
          {list.detached.length > 0 ? (
            <>
              <Pressable
                testID="comments-loose"
                accessibilityRole="button"
                accessibilityState={{ expanded: showLoose }}
                onPress={() => setShowLoose(!showLoose)}
                style={{ marginTop: 14, minHeight: 44, flexDirection: 'row', alignItems: 'center', gap: 6 }}
              >
                <Icon name={showLoose ? 'chevron-down' : 'chevron-right'} size={16} color={p.ink3} />
                <Text style={{ flexShrink: 1, fontSize: 14, color: p.ink2 }}>
                  {list.detached.length === 1 ? es.comments.detachedOne : es.comments.detachedMany.replace('{count}', String(list.detached.length))}
                </Text>
              </Pressable>
              {showLoose ? (
                <Group ring={ring}>
                  {list.detached.map((row, index) => (
                    <Card key={row.id} row={row} first={index === 0} ctl={ctl} rootName={null} onGo={null} onAsk={onAsk} />
                  ))}
                </Group>
              ) : null}
            </>
          ) : null}
        </>
      )}
    </View>
  );
}
