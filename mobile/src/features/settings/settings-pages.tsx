// The pages Ajustes opens from its rows: «Qué modelo hace cada tarea», «Ortografía y norma», «Apariencia» and «Letra y tamaño». The
// first two are the Mac's settings: shown as the Mac last said them, changed through the hub, and what she asked while the Mac is away
// waits under its row. The other two are this device's look, kept in the space's settings by the desktop's own functions.
import { useCallback, useEffect, useRef, useState } from 'react';
import { Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import type { Appearance, Font, SpellingEdit, SpellingSettings, Task } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useLaunchStep } from '../../platform/launch-step';
import { useAi } from '../team/ai-context';
import { useHub } from '../phone/hub-context';
import { useLook } from '../../space/look-context';
import { outcomeOfCall, type ReviewedLike } from '../../space/reviewed';
import { useSpace } from '../../space/space-context';
import { useEngine, useFresh } from '../../space/use-fresh';
import {
  APPEARANCES,
  FONTS,
  SIZES,
  appearanceLabel,
  fontLabel,
  modelChoice,
  modelsCall,
  type ModelChoice,
  modelsNote,
  parseRoutes,
  spellingPage,
  parseModelList,
  taskRows,
  type Option,
  type TaskRow,
} from './settings-model';
import { settingsCopy as copy } from '../../copy/settings-copy';
import { usePalette } from '../../theme/palette';
import { Icon } from '../../ui/Icon';
import { Btn, Foot, Group, Row, Sec, faceOf } from '../../ui/kit';
import { AppModal } from '../../ui/modal';
import { useSecondReadingSetting } from '../review/use-second-reading';
import { Switch } from '../../ui/page-parts';
import { Rows } from '../../ui/skeletons';
import { AnswerWait, WaitMark } from '../../ui/waits';

export type SettingsPage = 'models' | 'spelling' | 'appearance' | 'text';

/** What a launch of the journeys asks of a page; read only in a build made with `EXPO_PUBLIC_E2E=1`. */
export interface PageLaunch {
  readonly choose?: string;
}

const Check = () => {
  const p = usePalette();
  return <Icon name="check" size={20} color={p.moss} />;
};

// ---------------------------------------------------------------------------------------------------------------------
// «Qué modelo hace cada tarea»
// ---------------------------------------------------------------------------------------------------------------------

interface ModelsSpace {
  macModels(): string | undefined;
  macModelList(): string | undefined;
}

function useMacModels() {
  const { space } = useSpace();
  const { state: link } = useHub();
  const { client, onSent } = useAi();
  const port: ModelsSpace | null = space;
  const read = useCallback(() => {
    try {
      return parseRoutes(port?.macModels());
    } catch {
      return null;
    }
  }, [port]);
  const readList = useCallback(() => {
    try {
      return parseModelList(port?.macModelList?.());
    } catch {
      return parseModelList(undefined);
    }
  }, [port]);
  const [routes, setRoutes] = useState(read);
  const [list, setList] = useState(readList);
  const reload = useCallback(() => {
    setRoutes(read());
    setList(readList());
  }, [read, readList]);
  const fresh = useFresh();
  useEffect(reload, [reload, ...fresh]);
  const connected = link.kind === 'connected';
  const [asking, setAsking] = useState(false);
  // What the Mac keeps is asked when the page opens and the Mac answers; the phone keeps the answer.
  useEffect(() => {
    if (!connected || !client) return undefined;
    let here = true;
    setAsking(true);
    const answered = () => {
      reload();
      if (here) setAsking(false);
    };
    client.ask(modelsCall(null), false).then(answered, answered);
    return () => {
      here = false;
    };
  }, [connected, client, reload]);
  useEffect(() => onSent((sent) => (sent.conversationId === 'models' ? reload() : undefined)), [onSent, reload]);
  return { routes, list, reload, connected, asking };
}

/** Where the choice that the Mac is being told spins until the Mac has it. */
interface Telling {
  readonly group: string;
  readonly value: string;
}

function ChoiceGroup({ title, options, value, onChoose, telling, testID, group = testID }: { title: string; options: readonly Option[]; value: string; onChoose: (value: string) => void; telling: Telling | null; testID: string; group?: string }) {
  const end = (option: Option) => {
    if (telling?.group === group && telling.value === option.value) return <WaitMark waiting doing={option.label} />;
    return option.value === value ? <Check /> : undefined;
  };
  return (
    <>
      <Sec>{title}</Sec>
      {parted(options).map((part, at) => (
        <Group key={part[0]?.value} oneOf={title} testID={at ? `${testID}-earlier` : testID} style={at ? { marginTop: 8 } : undefined}>
          {part.map((option) => (
            <Row key={option.value} title={option.label} trailing={end(option)} checked={option.value === value} onPress={telling ? undefined : () => onChoose(option.value)} testID={`${group}-${option.value || 'default'}`} />
          ))}
        </Group>
      ))}
    </>
  );
}

/** The options as the sheets they are drawn on: a tool's earlier versions go on one of their own. */
function parted(options: readonly Option[]): readonly (readonly Option[])[] {
  const at = options.findIndex((option) => option.ruled);
  return at < 0 ? [options] : [options.slice(0, at), options.slice(at)];
}

/** The sheet of one task: the desktop's two selects as two lists, the one it holds now ticked. */
function TaskSheet({ row, onChoose, onClose }: { row: TaskRow; onChoose: (change: { model: string } | { effort: string }) => Promise<void>; onClose: () => void }) {
  const p = usePalette();
  const [telling, setTelling] = useState<Telling | null>(null);
  const [unsent, setUnsent] = useState(false);
  const tell = (now: Telling, change: { model: string } | { effort: string }) => {
    setTelling(now);
    setUnsent(false);
    const told = () => setTelling(null);
    onChoose(change).then(told, () => {
      told();
      setUnsent(true);
    });
  };
  const pick = (model: string) => tell({ group: 'model', value: model }, { model });
  return (
    <AppModal visible animationType="slide" presentationStyle="pageSheet" onRequestClose={onClose}>
      <View testID="task-sheet" style={{ flex: 1, backgroundColor: p.window }}>
        <View style={{ height: 56, flexDirection: 'row', alignItems: 'center', paddingHorizontal: 16 }}>
          <Text accessibilityRole="header" style={{ flex: 1, fontSize: 17, fontWeight: '600', color: p.ink }}>
            {row.name}
          </Text>
          <Btn small variant="quiet" label={copy.close} onPress={onClose} testID="task-sheet-close" />
        </View>
        <ScrollView testID="task-sheet-scroll" contentContainerStyle={{ paddingHorizontal: 16, paddingBottom: 32 }}>
          <Foot style={{ marginHorizontal: 4 }}>{row.hint}</Foot>
          <ChoiceGroup title={copy.model} options={row.models.slice(0, 1)} value={row.model} onChoose={pick} telling={telling} testID="model" />
          {row.groups.map((models) => (
            <ChoiceGroup key={models.title} title={models.title} options={models.options} value={row.model} onChoose={pick} telling={telling} testID={`models-${models.title}`} group="model" />
          ))}
          <ChoiceGroup title={copy.effort} options={row.efforts} value={row.effort} onChoose={(effort) => tell({ group: 'effort', value: effort }, { effort })} telling={telling} testID="effort" />
          {row.note ? <Foot>{row.note}</Foot> : null}
          {unsent ? <Foot>{es.chat.sendError}</Foot> : null}
        </ScrollView>
      </View>
    </AppModal>
  );
}

export function ModelsPage({ launch }: { launch?: PageLaunch }) {
  const { standing, queue, client, refresh } = useAi();
  const { routes, list, reload, connected, asking } = useMacModels();
  const [open, setOpen] = useState<Task | null>(null);
  const rows = routes ? taskRows(routes, queue, list) : [];
  const choose = useCallback(
    async (row: TaskRow, choice: ModelChoice) => {
      if (!client) return;
      // It throws when it cannot be kept, and then the one that waits stays.
      const going = client.submit(modelsCall(choice), '');
      // Her newer choice for the task takes the place of the one that waits.
      if (row.waiting) client.discard(row.waiting.id);
      await going;
      refresh();
      reload();
      setOpen(null);
    },
    [client, refresh, reload],
  );
  useLaunchChoice(launch, rows, choose);
  useLaunchStep('task', (task) => setOpen(task as Task), rows.length > 0);
  const shown = rows.find((row) => row.task === open) ?? null;
  // While the Mac is asked for the first time there is nothing to say of what it keeps.
  const firstAnswer = asking && routes === null;
  const note = firstAnswer ? null : modelsNote(standing, routes !== null, connected);
  return (
    <View testID="models-page">
      <Foot style={{ marginTop: 4, marginBottom: 6 }}>{es.settings.perTaskHint}</Foot>
      {note ? <Foot style={{ marginBottom: 6 }}>{note}</Foot> : null}
      {rows.length ? (
        <Group testID="task-rows">
          {rows.map((row) => (
            <Row key={row.task} title={row.name} detail={row.note ?? undefined} meta={row.meta} chevron="right" dimmed={standing === 'none'} onPress={() => setOpen(row.task)} testID={`task-${row.task}`} />
          ))}
        </Group>
      ) : firstAnswer ? (
        <AnswerWait who={es.waits.mac} title={es.waits.askingMac} testID="models-asking">
          <Rows count={8} icon={false} />
        </AnswerWait>
      ) : null}
      <SecondReadingRow connected={connected} />
      {shown ? <TaskSheet row={shown} onChoose={(change) => choose(shown, modelChoice(shown.route, change))} onClose={() => setOpen(null)} /> : null}
    </View>
  );
}

/** «Segunda lectura antes de aprobar», under the tasks: drawn once the Mac has said how it is. */
function SecondReadingRow({ connected }: { connected: boolean }) {
  const { on, saving, failed, toggle } = useSecondReadingSetting(connected);
  if (on === null) return null;
  const copy = es.secondReading;
  return (
    <View style={{ marginTop: 16 }}>
      <Group testID="second-reading-setting">
        <Row title={copy.setting} trailing={saving ? <WaitMark waiting doing={copy.setting} /> : <Switch on={on} />} onPress={connected ? toggle : undefined} testID="second-reading-toggle" />
      </Group>
      <Foot style={{ marginTop: 6 }}>{failed ? copy.settingFailed : copy.settingHint}</Foot>
    </View>
  );
}

/** `choose=close:opus:high` makes that choice once the page holds the task: the journeys' way to a choice. */
function useLaunchChoice(launch: PageLaunch | undefined, rows: readonly TaskRow[], choose: (row: TaskRow, choice: ModelChoice) => Promise<void>) {
  const done = useRef(false);
  useEffect(() => {
    if (done.current || !launch?.choose) return;
    const [task, model, effort] = launch.choose.split(':');
    const row = rows.find((candidate) => candidate.task === task);
    if (!row) return;
    done.current = true;
    void choose(row, { task: row.task, model: model || null, effort: (effort || null) as ModelChoice['effort'] });
  }, [launch, rows, choose]);
}

// ---------------------------------------------------------------------------------------------------------------------
// «Ortografía y norma»
// ---------------------------------------------------------------------------------------------------------------------

interface SpellingSpace {
  spellingSettings(editJson: string | undefined): ReviewedLike;
  changeSpelling(editJson: string): ReviewedLike;
}

function WordRow({ word, onRemove }: { word: string; onRemove: () => void }) {
  const p = usePalette();
  return (
    <Row
      title={word}
      trailing={
        <Pressable accessibilityRole="button" accessibilityLabel={es.spelling.remove.replace('{word}', word)} onPress={onRemove} hitSlop={10} testID={`remove-${word}`}>
          <Icon name="x" size={18} color={p.ink3} />
        </Pressable>
      }
    />
  );
}

function AddWord({ onAdd }: { onAdd: (word: string) => boolean }) {
  const p = usePalette();
  const [word, setWord] = useState('');
  const add = () => {
    if (word.trim() && onAdd(word.trim())) setWord('');
  };
  return (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8, marginTop: 8 }}>
      <TextInput
        testID="add-word"
        accessibilityLabel={es.spelling.addLabel}
        placeholder={es.spelling.placeholder}
        placeholderTextColor={p.ink3}
        value={word}
        onChangeText={setWord}
        onSubmitEditing={add}
        autoCapitalize="none"
        autoCorrect={false}
        spellCheck={false}
        returnKeyType="done"
        style={{ flex: 1, minHeight: 44, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.raised, fontSize: 17, color: p.ink }}
      />
      <Btn small variant="secondary" label={es.spelling.add} disabled={!word.trim()} onPress={add} testID="add-word-button" />
    </View>
  );
}

export function SpellingSettingsPage({ launch }: { launch?: PageLaunch }) {
  const { space } = useSpace();
  const { queue, refresh, flush } = useAi();
  const port: SpellingSpace | null = space;
  const [changed, setChanged] = useState(0);
  const [failed, setFailed] = useState(false);
  // The Mac's answer reaches the phone's own settings when they meet: what the page shows is read again as the queue moves.
  const settings = useEngine(() => {
    if (!port) return null;
    const out = outcomeOfCall<SpellingSettings>(() => port.spellingSettings(undefined));
    return out.kind === 'done' ? out.value : null;
  }, [port], [queue, changed]);
  const change = useCallback(
    (edit: SpellingEdit): boolean => {
      if (!port) return false;
      const out = outcomeOfCall<SpellingSettings>(() => port.changeSpelling(JSON.stringify(edit)));
      setFailed(out.kind !== 'done');
      setChanged((n) => n + 1);
      refresh();
      void flush();
      return out.kind === 'done';
    },
    [port, refresh, flush],
  );
  useLaunchEdit(launch, settings !== null, change);
  if (!settings) return port ? <Foot>{copy.spellingUnread}</Foot> : null;
  const page = spellingPage(settings, queue);
  return (
    <View testID="spelling-page">
      <Foot style={{ marginTop: 4, marginBottom: 6 }}>{copy.spellingFrom}</Foot>
      <Sec>{es.spelling.heading}</Sec>
      <Foot style={{ marginTop: 0, marginBottom: 6 }}>{es.spelling.dictionary}</Foot>
      {page.words.length ? (
        <Group testID="words">
          {page.words.map((word) => (
            <WordRow key={word} word={word} onRemove={() => change({ kind: 'remove', word })} />
          ))}
        </Group>
      ) : (
        <Foot style={{ marginTop: 0 }}>{es.spelling.dictionaryEmpty}</Foot>
      )}
      <AddWord onAdd={(word) => change({ kind: 'add', word })} />
      <Group style={{ marginTop: 18 }}>
        <Row title={es.spelling.toggle} trailing={<Switch on={page.enabled} />} onPress={() => change({ kind: 'enable', enabled: !page.enabled })} testID="spell-while-typing" />
      </Group>
      <Sec>{es.spelling.normHeading}</Sec>
      <Group testID="norm-rules">
        {page.rules.map((rule) => (
          <Row key={rule.rule} title={rule.label} trailing={<Switch on={rule.on} />} onPress={() => change({ kind: 'normRule', rule: rule.rule, enabled: !rule.on })} testID={`norm-${rule.rule}`} />
        ))}
      </Group>
      <Foot>{es.spelling.normIntro}</Foot>
      {page.note ? <Foot>{page.note}</Foot> : null}
      {failed ? <Foot>{es.spelling.failed}</Foot> : null}
    </View>
  );
}

/** `choose=add:Ciénaga`, `choose=remove:Ciénaga` or `choose=rule:dash:off`, once the page has read the settings. */
function useLaunchEdit(launch: PageLaunch | undefined, ready: boolean, change: (edit: SpellingEdit) => boolean) {
  const done = useRef(false);
  useEffect(() => {
    if (done.current || !ready || !launch?.choose) return;
    done.current = true;
    const [kind, value, state] = launch.choose.split(':');
    if (kind === 'add' || kind === 'remove') change({ kind, word: value ?? '' });
    if (kind === 'rule') change({ kind: 'normRule', rule: value as never, enabled: state !== 'off' });
  }, [launch, ready, change]);
}

// ---------------------------------------------------------------------------------------------------------------------
// «Apariencia» and «Letra y tamaño»
// ---------------------------------------------------------------------------------------------------------------------

export function AppearancePage({ launch }: { launch?: PageLaunch }) {
  const { appearance, chooseAppearance, failed } = useLook();
  useLaunchOnce(launch, (value) => APPEARANCES.includes(value as Appearance) && chooseAppearance(value as Appearance));
  return (
    <View testID="appearance-page">
      <Sec first>{es.settings.theme}</Sec>
      <Group oneOf={es.settings.theme}>
        {APPEARANCES.map((value) => (
          <Row key={value} title={appearanceLabel(value)} checked={value === appearance} trailing={value === appearance ? <Check /> : undefined} onPress={() => chooseAppearance(value)} testID={`appearance-${value}`} />
        ))}
      </Group>
      {failed ? <Foot>{es.settings.failed}</Foot> : null}
    </View>
  );
}

export function TextPage({ launch }: { launch?: PageLaunch }) {
  const { text, chooseText, failed } = useLook();
  useLaunchOnce(launch, (value) => {
    const [font, size] = value.split(':');
    chooseText({ ...text, font: FONTS.includes(font as Font) ? (font as Font) : text.font, size: Number(size) || text.size });
  });
  return (
    <View testID="text-page">
      <Sec first>{es.settings.font}</Sec>
      <Group oneOf={es.settings.font}>
        {FONTS.map((font) => (
          <Row
            key={font}
            title={fontLabel(font)}
            titleStyle={faceOf(font)}
            checked={font === text.font}
            trailing={font === text.font ? <Check /> : undefined}
            onPress={() => chooseText({ ...text, font })}
            testID={`font-${font}`}
          />
        ))}
      </Group>
      <Sec>{es.settings.size}</Sec>
      <Group oneOf={es.settings.size}>
        {SIZES.map((size) => (
          <Row key={size} title={String(size)} checked={size === text.size} trailing={size === text.size ? <Check /> : undefined} onPress={() => chooseText({ ...text, size })} testID={`size-${size}`} />
        ))}
      </Group>
      {failed ? <Foot>{es.settings.textFailed}</Foot> : null}
    </View>
  );
}

function useLaunchOnce(launch: PageLaunch | undefined, act: (value: string) => void) {
  const done = useRef(false);
  useEffect(() => {
    if (done.current || !launch?.choose) return;
    done.current = true;
    act(launch.choose);
  }, [launch, act]);
}

/** The title each page is drawn under. */
export function pageTitle(page: SettingsPage): string {
  return { models: es.settings.perTask, spelling: copy.spelling, appearance: copy.appearance, text: copy.text }[page];
}

/** The page a row opens, by its name in a launch: `page=models`. */
export function pageOf(name: string | undefined): SettingsPage | null {
  return name === 'models' || name === 'spelling' || name === 'appearance' || name === 'text' ? name : null;
}

/** The page itself. */
export function PageBody({ page, launch }: { page: SettingsPage; launch?: PageLaunch }) {
  switch (page) {
    case 'models':
      return <ModelsPage launch={launch} />;
    case 'spelling':
      return <SpellingSettingsPage launch={launch} />;
    case 'appearance':
      return <AppearancePage launch={launch} />;
    case 'text':
      return <TextPage launch={launch} />;
  }
}
