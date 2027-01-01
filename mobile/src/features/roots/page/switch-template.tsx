// «Cambiar de plantilla»: the template first, and then, before anything changes, what the root gains and that it keeps what
// is written (E143).
import { es, fill } from '@ui/copy/es';
import { list } from '@ui/rules/story/discoveries';
import { BLANK } from '@ui/rules/roots/templates';
import { useState } from 'react';
import { Text, View } from 'react-native';

import { attempt } from '../../../space/roots-reads';
import { usePalette } from '../../../theme/palette';
import { Btn } from '../../../ui/kit';
import { Chips } from '../../../ui/roots-kit';
import { Dialog } from '../../../ui/sheet';
import { readSwitch } from './bridge';
import { usePagesSpace, type OpenRoot } from './use-root';

export function SwitchTemplate({ open, close }: { open: OpenRoot; close: () => void }) {
  const p = usePalette();
  const space = usePagesSpace();
  const [chosen, setChosen] = useState('');
  const now = open.template?.id ?? BLANK;
  const options = [...open.templates.map((one) => ({ id: one.id, label: one.title })), { id: BLANK, label: es.templates.blank }];
  const title = options.find((one) => one.id === chosen)?.label ?? chosen;
  const gains = chosen && space ? (attempt(() => readSwitch(space, open.work, open.root, chosen))?.gains ?? []) : [];
  const change = () => {
    close();
    open.session.changeTemplate(chosen, fill(es.templates.switchedToast, { name: open.shortName, template: title }));
  };
  const said = chosen ? [gains.length ? fill(es.templates.gainsSaid, { list: list(gains) }) : '', es.templates.keepsAll].filter(Boolean).join(' ') : es.templates.switchBody;
  return (
    <Dialog onClose={close} testID="switch-dialog">
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>
        {chosen ? fill(es.templates.switchTo, { template: title }) : es.templates.switchTitle}
      </Text>
      <Text testID="switch-said" style={{ marginTop: 6, marginBottom: 12, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{said}</Text>
      {chosen ? null : <Chips options={options} value={now} onChange={(id) => (id === now ? undefined : setChosen(id))} label={es.templates.switchTitle} testID="template-chip" />}
      <View style={{ flexDirection: 'row', justifyContent: 'flex-end', gap: 8, marginTop: 14 }}>
        <Btn small variant="secondary" label={es.templates.cancel} onPress={close} testID="switch-cancel" />
        {chosen ? <Btn small label={es.templates.confirmSwitch} onPress={change} testID="switch-confirm" /> : null}
      </View>
    </Dialog>
  );
}
