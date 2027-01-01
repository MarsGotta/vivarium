// «Publicar la obra…» as a sheet (MovilLibre «Mientras se guarda» and «Guardado»), with the words of the Mac's dialog.
import { useState } from 'react';
import { ActivityIndicator, Text, View, useWindowDimensions } from 'react-native';
import type { BookReceipt, BookSummary } from '@engine/bindings';
import { bookCopy as copy } from '@ui/copy/book';
import { agree, es, fill } from '@ui/copy/es';
import { lowerFirst } from '@ui/rules/phrases';
import { asideOf, changedLine, everythingHint, failureOf, onlyHint, staysLine } from '@ui/rules/publishing/book';
import { savedLine } from '@ui/rules/phrases';
import { longDate } from '@ui/rules/dates';

import { useLaunchStep } from '../../platform/launch-step';
import { usePublishWork, type PublishWorkState } from './use-publish-work';
import { usePalette } from '../../theme/palette';
import { Checks, Choices } from '../../ui/choices';
import { Btn, Eyebrow, Foot, IconButton, prose } from '../../ui/kit';
import { Sheet } from '../../ui/sheet';
import { bookPhone } from '../../copy/copy';
import { shareFiles } from './share';
import { titleCap } from '../../ui/title-cap';


const lastPart = (folder: string | null): string => folder?.replace(/\/+$/, '').split('/').pop() ?? '';

function Heading({ children }: { children: string }) {
  const p = usePalette();
  return <Text accessibilityRole="header" maxFontSizeMultiplier={titleCap(22)} style={[prose(true, 22), { marginBottom: 8, fontSize: 22, lineHeight: 28, color: p.ink }]}>{children}</Text>;
}

function Line({ children, alert }: { children: string; alert?: boolean }) {
  const p = usePalette();
  return (
    <Text {...(alert ? { accessibilityRole: 'alert' as const } : {})} style={{ marginBottom: 8, fontSize: 15, lineHeight: 21, color: p.ink2 }}>
      {children}
    </Text>
  );
}

function Actions({ children }: { children: React.ReactNode }) {
  return <View style={{ flexDirection: 'row', justifyContent: 'flex-end', flexWrap: 'wrap', gap: 8, marginTop: 14 }}>{children}</View>;
}

function What({ state, book }: { state: PublishWorkState; book: BookSummary }) {
  return (
    <>
      {book.done === 0 ? (
        <Line>{`${copy.nothing}. ${fill(copy.nothingHint, { article: lowerFirst(agree(es.outside.article, book.gender)), noun: book.noun })}`}</Line>
      ) : null}
      <Choices
        testID="book-what"
        value={state.choice.all ? 'all' : 'only'}
        onPick={(id) => state.pick({ all: id === 'all' })}
        choices={[
          { id: 'only', label: book.installments ? copy.onlyPublished : copy.onlyApproved, note: onlyHint(book) },
          { id: 'all', label: copy.everything, note: everythingHint(book) },
        ]}
      />
    </>
  );
}

/** What stays on the device, counting only what there is: nothing is said of a zero. */
function staying(book: BookSummary): string | null {
  if (book.comments > 0 && book.onlyMe > 0) return staysLine(book);
  const [count, one, many] = book.comments > 0 ? [book.comments, copy.comment, copy.comments] : [book.onlyMe, copy.onlyMe, copy.onlyMes];
  if (count === 0) return null;
  return fill(count === 1 ? bookPhone.staysOne : bookPhone.staysMany, { what: count === 1 ? one : fill(many, { count: String(count) }) });
}

function With({ state, book }: { state: PublishWorkState; book: BookSummary }) {
  const aside = asideOf(book);
  const { choice } = state;
  const stays = staying(book);
  const byline = book.author ? fill(copy.frontBy, { work: book.title, author: book.author }) : book.title;
  const checks = [
    { id: 'front', label: copy.front, note: byline, on: choice.front },
    { id: 'index', label: copy.index, note: copy.indexHint, on: choice.index },
    ...(aside ? [{ id: 'tables', label: aside.label, note: aside.count, on: choice.tables }] : []),
    { id: 'sources', label: copy.sources, note: copy.sourcesHint, on: choice.sources ?? false },
  ];
  return (
    <View style={{ marginTop: 16 }}>
      <Eyebrow>{copy.with}</Eyebrow>
      <Checks testID="book-with" checks={checks} onToggle={(id) => state.pick({ [id]: !checks.find((one) => one.id === id)?.on })} />
      {stays ? <Foot>{stays}</Foot> : null}
    </View>
  );
}

function Asking({ state, book }: { state: PublishWorkState; book: BookSummary }) {
  const wide = useWindowDimensions().width >= 700;
  const day = book.publishedOn;
  const changed = changedLine(book);
  return (
    <>
      {day ? <Line>{[fill(copy.marked, { day: longDate(day) }), changed, changed ? book.changed.join(' · ') : null].filter(Boolean).join('\n')}</Line> : null}
      {book.recordUnread ? <Line>{copy.unreadRecord}</Line> : null}
      <Line>{copy.intro}</Line>
      <What {...{ state, book }} />
      <With {...{ state, book }} />
      {/* One button, the whole width of the sheet on the iPhone and at its right on the iPad. */}
      <View style={{ marginTop: 14, alignItems: wide ? 'flex-end' : 'stretch' }}>
        <Btn label={day ? copy.again : bookPhone.save} onPress={() => void state.save(true)} testID="book-save" />
      </View>
    </>
  );
}

function Failed({ state, receipt, close }: { state: PublishWorkState; receipt: BookReceipt; close: () => void }) {
  const failed = failureOf({ ...receipt, folder: lastPart(receipt.folder) });
  if (!failed) return null;
  return (
    <>
      <Heading>{failed.heading}</Heading>
      <Line alert>{failed.why}</Line>
      {failed.kept ? <Line>{failed.kept}</Line> : null}
      <Actions>
        <Btn small variant="quiet" label={copy.close} onPress={close} testID="book-close" />
        <Btn small label={copy.retry} onPress={() => void state.save(receipt.failed.some((one) => one.why !== 'full'))} testID="book-retry" />
      </Actions>
    </>
  );
}

function Saved({ state, receipt, close }: { state: PublishWorkState; receipt: BookReceipt; close: () => void }) {
  const [refused, setRefused] = useState<string | null>(null);
  const mark = () => {
    const why = state.mark();
    return why ? setRefused(why) : close();
  };
  return (
    <>
      <Heading>{savedLine(copy.saved, receipt.picturesLeft)}</Heading>
      <Line>{fill(bookPhone.where, { folder: lastPart(receipt.folder) })}</Line>
      {refused ? <Line alert>{refused}</Line> : null}
      <Actions>
        <Btn small variant="quiet" label={copy.later} onPress={close} testID="book-later" />
        <Btn small variant="secondary" label={bookPhone.share} onPress={() => shareFiles(receipt)} testID="book-share" />
        <Btn small label={copy.mark} onPress={mark} testID="book-mark" />
      </Actions>
    </>
  );
}

function Body({ state, close }: { state: PublishWorkState; close: () => void }) {
  const p = usePalette();
  const { step, summary, unread } = state;
  if (unread) return <Line alert>{copy.unread}</Line>;
  if (step.kind === 'saved') {
    return step.receipt.failed.length ? <Failed {...{ state, close }} receipt={step.receipt} /> : <Saved {...{ state, close }} receipt={step.receipt} />;
  }
  if (!summary) return <ActivityIndicator color={p.ink3} />;
  if (step.kind === 'saving') {
    return (
      <View testID="book-saving">
        <Line>{copy.saving}</Line>
        <ActivityIndicator color={p.ink3} />
        <Actions>
          <Btn small variant="secondary" label={copy.cancel} onPress={state.cancel} testID="book-stop" />
        </Actions>
      </View>
    );
  }
  return <Asking state={state} book={summary} />;
}

/** The sheet's head as the boards draw it: the title in the middle and the close button on its line. */
function Head({ title, onClose }: { title: string; onClose: () => void }) {
  const p = usePalette();
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', marginBottom: 8 }}>
      <View style={{ width: 44 }} />
      <Text accessibilityRole="header" maxFontSizeMultiplier={1.4} style={{ flex: 1, textAlign: 'center', fontSize: 17, fontWeight: '600', color: p.ink }}>{title}</Text>
      <View style={{ width: 44, alignItems: 'flex-end' }}>
        <IconButton name="x" label={copy.close} onPress={onClose} testID="book-close-sheet" />
      </View>
    </View>
  );
}

export function PublishWork({ work, onClose }: { work: string; onClose: () => void }) {
  const state = usePublishWork(work);
  const asking = state.step.kind !== 'saved';
  const close = () => (state.step.kind === 'saving' ? undefined : onClose());
  useLaunchStep('book-save', () => void state.save(true), state.summary !== null);
  return (
    <Sheet onClose={close} testID="publish-work" window={asking}>
      {asking ? <Head title={bookPhone.title} onClose={close} /> : null}
      <Body state={state} close={onClose} />
    </Sheet>
  );
}
