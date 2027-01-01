// The editor of a template (PlantillaPersona): what is seen when a root is made and what is offered later, ordered by hand.
import { lowerFirst } from '@ui/rules/phrases';
import type { TemplatePlace, TemplatePropertyEdit, TemplatePropertyView, TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { dropped, freeName, places } from '@ui/rules/roots/templates';
import { useState } from 'react';
import { Text, View, useWindowDimensions } from 'react-native';

import { openRoot } from '../../../space/routes';
import { useLaunchStep } from '../../../platform/launch-step';
import { shellFor } from '../../../platform/layout';
import { LargeTitle } from '../../../ui/phone';
import { NewRootFrom } from './new-root';
import { usePalette } from '../../../theme/palette';
import { ActionMenu, type Action } from '../../../ui/action-menu';
import { Btn, Foot, Group, Row, Sec } from '../../../ui/kit';
import { Page } from '../../../shell/page';
import { Sortable } from '../../../ui/sortable';
import { UndoToast } from '../../../ui/undo-toast';
import { Ask, copyOf, HoldsDialog, NameSheet } from './dialogs';
import { TemplateProperty } from './property';
import { keptWords, renamedWords, rootsWith, type Templates } from './use-templates';

type Dialog =
  | { readonly kind: 'rename' | 'duplicate' | 'delete' | 'reset' | 'copy' | 'create-root' }
  | { readonly kind: 'holds'; readonly property: string; readonly holds: string };

interface EditorProps {
  readonly state: Templates;
  readonly template: TemplateView;
  readonly back: () => void;
  readonly open: (id: string | null) => void;
}

/** Every change the editor makes, each told as the Mac tells it. */
function changes({ state, template, back }: EditorProps) {
  const { space, work } = state;
  const words = es.templates;
  return {
    add: () => {
      const name = freeName(template.properties, words.newProperty);
      return state.change(() => space.addTemplateProperty(work, template.id, JSON.stringify({ name, holds: 'text', shownAtCreation: false }))) ? name : null;
    },
    edit: (name: string, edit: TemplatePropertyEdit) => {
      const roots = state.write<number>(() => space.changeTemplateProperty(work, template.id, name, JSON.stringify(edit)));
      if (roots !== null && edit.name && edit.name !== name) state.tell(renamedWords(roots, name, edit.name), true);
    },
    arrange: (order: TemplatePlace[]) => void state.change(() => space.arrangeTemplate(work, template.id, JSON.stringify(order))),
    removeProperty: (property: TemplatePropertyView) => {
      const kept = rootsWith(state, template, property.name, property.holds);
      if (state.change(() => space.removeTemplateProperty(work, template.id, property.name))) state.tell(fill(words.removed, { property: property.name, kept: keptWords(kept) }), true);
    },
    holds: (property: string, holds: string) => state.change(() => space.changeTemplateHolds(work, template.id, property, holds)),
    remove: () => {
      if (!state.change(() => space.deleteTemplate(work, template.id))) return;
      back();
      state.tell(words.deletedToast, true);
    },
    reset: () => {
      if (state.change(() => space.resetTemplate(work, template.id))) state.tell(fill(words.resetToast, { name: template.title, species: state.species }), true);
    },
  };
}

function menuOf({ state, template }: EditorProps, ask: (dialog: Dialog) => void, remove: () => void): Action[] {
  const words = es.templates;
  const actions: (Action | null)[] = [
    { label: words.rename, onPress: () => ask({ kind: 'rename' }), testID: 'menu-rename' },
    { label: words.duplicateMenu, onPress: () => ask({ kind: 'duplicate' }), testID: 'menu-duplicate' },
    state.trees.length ? { label: words.copyTo, onPress: () => ask({ kind: 'copy' }), testID: 'menu-copy' } : null,
    template.shipped && template.changed ? { label: fill(words.reset, { species: state.species }), onPress: () => ask({ kind: 'reset' }), testID: 'menu-reset' } : null,
    // One no root uses goes without a question, and can be taken back.
    { label: words.remove, danger: true, onPress: () => (template.uses ? ask({ kind: 'delete' }) : remove()), testID: 'menu-delete' },
  ];
  return actions.filter((one): one is Action => one !== null);
}

/** The property she opened, in its sheet or at the right. */
function useDetail({ state, template }: EditorProps, done: ReturnType<typeof changes>, ask: (dialog: Dialog) => void) {
  const [chosen, setChosen] = useState<string | null>(null);
  const property = template.properties.find((one) => one.name === chosen) ?? null;
  if (!property) return { choose: setChosen, detail: null };
  const holds = (kind: string) => {
    if (rootsWith(state, template, property.name, kind)) ask({ kind: 'holds', property: property.name, holds: kind });
    else done.holds(property.name, kind);
  };
  const detail = (
    <TemplateProperty
      key={property.name}
      state={state}
      template={template}
      property={property}
      edit={(edit) => {
        done.edit(property.name, edit);
        if (edit.name) setChosen(edit.name);
      }}
      holds={holds}
      remove={() => (setChosen(null), done.removeProperty(property))}
      close={() => setChosen(null)}
    />
  );
  return { choose: setChosen, detail };
}

function Below({ template, ask }: { template: TemplateView; ask: (dialog: Dialog) => void }) {
  const words = es.templates;
  return (
    <>
      <View style={{ marginTop: 16, gap: 8 }}>
        <Btn wide label={words.createRoot} onPress={() => ask({ kind: 'create-root' })} testID="create-from-template" />
        <Btn wide variant="secondary" label={words.duplicate} onPress={() => ask({ kind: 'duplicate' })} testID="duplicate" />
      </View>
    </>
  );
}

export function TemplateEditor(props: EditorProps) {
  const { state, template, back } = props;
  const words = es.templates;
  const [dialog, setDialog] = useState<Dialog | null>(null);
  const [menu, setMenu] = useState(false);
  const { width } = useWindowDimensions();
  const done = changes(props);
  const { choose, detail } = useDetail(props, done, setDialog);
  useLaunchStep('template-property', choose);
  useLaunchStep('template-menu', () => setMenu(true));
  const wide = shellFor(width) === 'sidebar';
  const over = (
    <>
      {wide ? null : detail}
      {menu ? <ActionMenu at={{ x: width - 16, y: 70 }} actions={menuOf(props, setDialog, done.remove)} onClose={() => setMenu(false)} testID="template-menu" /> : null}
      {dialog ? <Dialogs {...props} dialog={dialog} close={() => setDialog(null)} done={done} /> : null}
      {state.toast ? <UndoToast text={state.toast.text} undo={state.toast.undo} dismiss={state.dismiss} /> : null}
    </>
  );
  return (
    <Page
      testID="plantilla"
      title={wide ? template.title : ''}
      crumb={words.title}
      back={{ label: words.title, onPress: back }}
      actions={[{ label: words.more, icon: 'ellipsis', onPress: () => setMenu(true), testID: 'template-more' }]}
      max={720}
      panel={wide ? detail : undefined}
      over={over}
    >
      <View style={{ marginHorizontal: -16 }}><LargeTitle>{template.title}</LargeTitle></View>
      <Foot style={{ marginHorizontal: 4, marginTop: 0 }}>{usedByWords(template)}</Foot>
      <Foot style={{ marginHorizontal: 4 }}>{`${words.base}: ${lowerFirst(words.baseDetail)} ${words.baseKept}`}</Foot>
      <Places template={template} shown arrange={done.arrange} choose={choose} />
      <Places template={template} shown={false} arrange={done.arrange} choose={choose} />
      <Group style={{ marginTop: 8 }}>
        <Row icon="plus" title={words.addProperty} onPress={() => choose(done.add())} testID="template-add-property" />
      </Group>
      <Below template={template} ask={setDialog} />
    </Page>
  );
}

function usedByWords(template: TemplateView): string {
  if (template.uses === 0) return es.templates.usedByNone;
  return template.uses === 1 ? es.templates.usedByOne : fill(es.templates.usedBy, { count: String(template.uses) });
}

/** The properties of one of the two groups; a long press shows the handles, and a drag past the edge changes of group. */
function Places({ template, shown, arrange, choose }: { template: TemplateView; shown: boolean; arrange: (order: TemplatePlace[]) => void; choose: (name: string) => void }) {
  const p = usePalette();
  const words = es.templates;
  const items = template.properties.filter((one) => one.shownAtCreation === shown);
  const order = places(template.properties);
  const move = (from: number, to: number) => {
    const name = items[from]?.name;
    if (!name || from === to) return;
    const rest = items.filter((one) => one.name !== name);
    arrange(dropped(order, name, shown, rest[to]?.name ?? null));
  };
  return (
    <>
      <Sec>{shown ? words.shown : words.offered}</Sec>
      {items.length ? (
        <View testID={shown ? 'places-shown' : 'places-offered'} style={{ borderRadius: 12, overflow: 'hidden', backgroundColor: p.raised }}>
          <Sortable
            items={items}
            keyOf={(one) => one.name}
            move={move}
            handle={words.drag}
            draw={(one, _, sort) => (
              <Row icon={es.rootPage.kinds[one.holds as 'text']?.icon} title={one.name} detail={one.help || undefined} meta={es.rootPage.kinds[one.holds as 'text']?.label ?? one.holds} onPress={() => choose(one.name)} onLongPress={sort} testID={`place-${one.name}`} />
            )}
          />
        </View>
      ) : (
        <Text style={{ marginHorizontal: 16, fontSize: 13, color: p.ink3 }}>{shown ? words.noneShown : words.noneOffered}</Text>
      )}
    </>
  );
}

function Dialogs({ state, template, open, dialog, close, done }: EditorProps & { dialog: Dialog; close: () => void; done: ReturnType<typeof changes> }) {
  const words = es.templates;
  const species = state.species;
  const run = (work: () => unknown) => () => (close(), void work());
  const create = (name: string, group: string, from: string | null) => {
    const made = state.write<string>(() => state.space.createTemplate(state.work, name, group, from ?? undefined));
    if (made) (close(), state.tell(words.createdToast, true), open(made));
  };
  switch (dialog.kind) {
    case 'rename':
      return <NameSheet state={state} renaming={template} from={null} save={(name, group) => state.change(() => state.space.renameTemplate(state.work, template.id, name, group)) && close()} close={close} openOne={open} />;
    case 'duplicate':
      return <NameSheet state={state} renaming={null} from={template.id} save={create} close={close} openOne={open} />;
    case 'delete':
      return (
        <Ask title={fill(words.deleteTitle, { name: template.title })} body={template.uses === 1 ? words.deleteOne : fill(words.deleteMany, { count: String(template.uses) })} confirm={words.confirmDelete} danger run={run(done.remove)} close={close} />
      );
    case 'reset':
      return <Ask title={fill(words.resetTitle, { species })} body={words.resetBody} confirm={words.confirmReset} run={run(done.reset)} close={close} />;
    case 'holds':
      return <HoldsOf state={state} template={template} dialog={dialog} close={close} run={run(() => done.holds(dialog.property, dialog.holds))} />;
    case 'copy':
      return (
        <Ask title={fill(words.copyTitle, { name: template.title })} confirm={words.cancel} run={close} close={close}>
          <Group style={{ marginTop: 10 }}>
            {state.trees.map((tree) => (
              <Row key={tree.id} title={tree.title} onPress={() => copyOf(state, template, tree.id) && close()} testID={`tree-${tree.id}`} />
            ))}
          </Group>
        </Ask>
      );
    default:
      return <NewRootFrom state={state} template={template} close={close} created={(id) => (close(), openRoot(state.work, id))} />;
  }
}

function HoldsOf({ state, template, dialog, close, run }: { state: Templates; template: TemplateView; dialog: { property: string; holds: string }; close: () => void; run: () => void }) {
  const preview = JSON.parse(state.space.previewTemplateHolds(state.work, template.id, dialog.property, dialog.holds));
  return <HoldsDialog preview={preview} property={dialog.property} holds={dialog.holds} template={template} run={run} close={close} />;
}
