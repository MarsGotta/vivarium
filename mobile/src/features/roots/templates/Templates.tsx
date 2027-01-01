// «Plantillas» (P26): what each template of the work proposes, and its editor. Changing one deletes nothing she has written.
import type { TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { BLANK } from '@ui/rules/roots/templates';
import { router, useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { View } from 'react-native';

import { useLaunchStep } from '../../../platform/launch-step';
import { LargeTitle } from '../../../ui/phone';
import { useWide } from '../../../ui/board';
import { Foot, Group, Row, Sec } from '../../../ui/kit';
import { Page } from '../../../shell/page';
import { UndoToast } from '../../../ui/undo-toast';
import { TemplateEditor } from './editor';
import { TemplateSummary } from './summary';
import { NameSheet } from './dialogs';
import { useTemplates, type Templates as State } from './use-templates';

const show = (work: string, template?: string) => router.setParams({ work, template: template ?? '' });

export function Templates() {
  const { work, template } = useLocalSearchParams<{ work?: string; template?: string }>();
  return work ? <Loaded key={work} work={work} chosen={template || null} /> : null;
}

function Loaded({ work, chosen }: { work: string; chosen: string | null }) {
  const state = useTemplates(work);
  if (!state) return null;
  const template = state.templates.find((one) => one.id === chosen);
  return template ? <TemplateEditor key={template.id} state={state} template={template} back={() => show(work)} open={(id) => show(work, id ?? undefined)} /> : <List state={state} />;
}

function List({ state }: { state: State }) {
  const words = es.templates;
  const wide = useWide();
  const [creating, setCreating] = useState(false);
  /** The template the new one starts from, and on the iPad the one whose summary stands at the right. */
  const [from, setFrom] = useState<string | null>(null);
  const [marked, setMarked] = useState<string | null>(null);
  const shown = wide ? (state.templates.find((one) => one.id === marked) ?? null) : null;
  const press = (id: string) => (wide ? setMarked(id) : show(state.work, id));
  const duplicate = () => (setFrom(shown?.id ?? null), setCreating(true));
  const stop = () => (setCreating(false), setFrom(null));
  useLaunchStep('new-template', () => setCreating(true));
  useLaunchStep('template-row', press);
  const own = state.templates.filter((one) => !one.shipped);
  const shipped = state.templates.filter((one) => one.shipped);
  const create = (name: string, group: string, from: string | null) => {
    const made = state.write<string>(() => state.space.createTemplate(state.work, name, group, from ?? undefined));
    if (!made) return;
    stop();
    state.tell(words.createdToast, true);
    show(state.work, made);
  };
  return (
    <Page
      testID="plantillas"
      title={wide ? words.title : ''}
      crumb={es.roots.tab}
      back={{ label: es.roots.tab, onPress: () => router.back() }}
      actions={[{ label: words.create, icon: 'plus', onPress: () => setCreating(true), testID: 'new-template' }]}
      max={720}
      panel={shown ? <TemplateSummary key={shown.id} template={shown} open={() => show(state.work, shown.id)} duplicate={duplicate} close={() => setMarked(null)} /> : undefined}
      over={
        <>
          {creating ? <NameSheet state={state} renaming={null} from={from} save={create} close={stop} openOne={(id) => show(state.work, id ?? undefined)} /> : null}
          {state.toast ? <UndoToast text={state.toast.text} undo={state.toast.undo} dismiss={state.dismiss} /> : null}
        </>
      }
    >
      <View style={{ marginHorizontal: -16 }}><LargeTitle>{words.title}</LargeTitle></View>
      <Foot style={{ marginTop: -6, marginHorizontal: 4, marginBottom: 10, fontSize: 14, lineHeight: 20 }}>{words.lead}</Foot>
      <Sec>{fill(words.ofSpecies, { species: state.species })}</Sec>
      <Rows templates={shipped} marked={shown?.id} press={press} />
      <Sec>{words.own}</Sec>
      {own.length ? <Rows templates={own} marked={shown?.id} press={press} /> : <Foot>{words.ownEmpty}</Foot>}
      <Sec>{words.without}</Sec>
      <Group>
        <Row icon="file" title={words.blank} detail={words.blankLead} testID={`template-row-${BLANK}`} />
      </Group>
      <Foot>{words.blankMeta}</Foot>
    </Page>
  );
}

function Rows({ templates, marked, press }: { templates: readonly TemplateView[]; marked?: string; press: (id: string) => void }) {
  return (
    <Group testID="template-rows">
      {templates.map((one) => (
        <Row
          key={one.id}
          icon={one.icon || 'file'}
          title={one.title}
          detail={one.properties.map((property) => property.name).join(' · ') || es.templates.noProperties}
          detailLines={1}
          meta={one.uses ? String(one.uses) : undefined}
          chevron="right"
          current={one.id === marked}
          onPress={() => press(one.id)}
          testID={`template-row-${one.id}`}
        />
      ))}
    </Group>
  );
}
