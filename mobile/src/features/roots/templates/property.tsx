// One property of a template: its name, what it holds and what the editor shows of it (PlantillaPropiedad).
import type { TemplatePropertyEdit, TemplatePropertyView, TemplateView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { useState } from 'react';
import { View } from 'react-native';

import { HoldsRows } from '../page/add-property';
import { Labelled, SavedText } from '../../../ui/field';
import { Btn, Group, Row } from '../../../ui/kit';
import { Switch } from '../../../ui/page-parts';
import { Panel } from '../../../ui/panel';
import type { Templates } from './use-templates';

interface Props {
  readonly state: Templates;
  readonly template: TemplateView;
  readonly property: TemplatePropertyView;
  readonly edit: (edit: TemplatePropertyEdit) => void;
  readonly holds: (holds: string) => void;
  readonly remove: () => void;
  readonly close: () => void;
}

export function TemplateProperty({ state, property, edit, holds, remove, close }: Props) {
  const words = es.templates;
  return (
    <Panel testID="template-property" grouped title={property.name} close={{ label: words.close, onPress: close }}>
      <Labelled label={words.name}>
        <SavedText testID="property-name" label={words.name} written={property.name} save={(name) => (name.trim() && name.trim() !== property.name ? edit({ name: name.trim() }) : undefined)} />
      </Labelled>
      <HoldsRows holds={property.holds} pick={(kind) => (kind === property.holds ? undefined : holds(kind))} />
      {property.holds === 'root' ? <Accepts state={state} property={property} edit={edit} /> : null}
      {property.holds === 'option' ? (
        <Labelled label={words.options} note={words.optionsHint}>
          <SavedText testID="property-options" label={words.options} written={property.options.join('\n')} save={(text) => edit({ options: text.split('\n').map((line) => line.trim()).filter(Boolean) })} multiline />
        </Labelled>
      ) : null}
      <Labelled label={words.help} note={words.helpNote}>
        <SavedText testID="property-help" label={words.help} written={property.help} save={(help) => edit({ help })} />
      </Labelled>
      <Group style={{ marginTop: 12 }}>
        <Row title={words.seenAtCreation} trailing={<Switch on={property.shownAtCreation} />} onPress={() => edit({ shownAtCreation: !property.shownAtCreation })} testID="seen-at-creation" />
      </Group>
      <View style={{ marginTop: 14 }}>
        <Btn wide variant="quiet" label={words.removeProperty} onPress={remove} testID="remove-template-property" />
      </View>
    </Panel>
  );
}

/** «Qué raíces» and «Cuántas». */
function Accepts({ state, property, edit }: { state: Templates; property: TemplatePropertyView; edit: (edit: TemplatePropertyEdit) => void }) {
  const words = es.templates;
  const [accepts, setAccepts] = useState(property.accepts);
  const toggle = (id: string) => {
    const next = accepts.includes(id) ? accepts.filter((one) => one !== id) : [...accepts, id];
    setAccepts(next);
    edit({ accepts: next });
  };
  return (
    <>
      <Labelled label={words.accepts}>
        <Group>
          <Row title={words.anyRoot} meta={accepts.length ? undefined : '✓'} onPress={() => (setAccepts([]), edit({ accepts: [] }))} testID="accepts-any" />
          {state.templates.map((one) => (
            <Row key={one.id} title={one.title} meta={accepts.includes(one.id) ? '✓' : undefined} onPress={() => toggle(one.id)} testID={`accepts-${one.id}`} />
          ))}
        </Group>
      </Labelled>
      <Labelled label={words.howMany}>
        <Group>
          {(['one', 'many'] as const).map((count) => (
            <Row key={count} title={words[count]} meta={(property.howMany ?? 'many') === count ? '✓' : undefined} onPress={() => edit({ howMany: count })} testID={`how-many-${count}`} />
          ))}
        </Group>
      </Labelled>
    </>
  );
}
