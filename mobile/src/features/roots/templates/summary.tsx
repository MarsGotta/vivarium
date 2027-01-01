// What a template proposes, beside the list on the iPad (iPadPlantillas): a touch shows it here, and «Abrir» takes her to its editor.
import type { TemplatePropertyView, TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { View } from 'react-native';

import { Btn, Group, Row, Sec } from '../../../ui/kit';
import { Panel } from '../../../ui/panel';

/** «Personajes en el lateral · 12 raíces». */
function standing(template: TemplateView): string {
  const words = es.templates;
  if (template.uses === 0) return fill(words.inSidebarLater, { group: template.group });
  const count = template.uses === 1 ? words.oneRoot : fill(words.manyRoots, { count: String(template.uses) });
  return fill(words.inSidebar, { group: template.group, count });
}

function Listed({ title, properties }: { title: string; properties: readonly TemplatePropertyView[] }) {
  if (!properties.length) return null;
  return (
    <>
      <Sec>{title}</Sec>
      <Group>
        {properties.map((one) => (
          <Row key={one.name} icon={es.rootPage.kinds[one.holds as 'text']?.icon} title={one.name} meta={es.rootPage.kinds[one.holds as 'text']?.label ?? one.holds} testID={`summary-${one.name}`} />
        ))}
      </Group>
    </>
  );
}

export function TemplateSummary({ template, open, duplicate, close }: { template: TemplateView; open: () => void; duplicate: () => void; close: () => void }) {
  const words = es.templates;
  return (
    <Panel testID="template-summary" grouped title={template.title} meta={standing(template)} close={{ label: words.close, onPress: close }}>
      <Listed title={words.shown} properties={template.properties.filter((one) => one.shownAtCreation)} />
      <Listed title={words.offeredShort} properties={template.properties.filter((one) => !one.shownAtCreation)} />
      <View style={{ marginTop: 24, gap: 8 }}>
        <Btn wide variant="secondary" label={words.open} onPress={open} testID="summary-open" />
        <Btn wide variant="quiet" label={words.duplicate} onPress={duplicate} testID="summary-duplicate" />
      </View>
    </Panel>
  );
}
