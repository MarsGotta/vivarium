// «Crear una raíz» from a template: only her name, as the «+» of Raíces asks it.
import type { RootView, TemplateView } from '@engine/bindings';
import { markFresh } from '../root/fresh';
import { es } from '@ui/copy/es';
import { useState } from 'react';

import { today } from '../model/clock';
import { Box, Labelled } from '../ui/field';
import { Ask } from './dialogs';
import type { Templates } from './use-templates';

export function NewRootFrom({ state, template, close, created }: { state: Templates; template: TemplateView; close: () => void; created: (id: string) => void }) {
  const [name, setName] = useState('');
  const create = () => {
    if (!name.trim()) return;
    try {
      const made = (JSON.parse(state.space.createRoot(state.work, template.id, name.trim(), today())) as RootView).summary.id;
      markFresh(state.work, made);
      created(made);
    } catch {
      close();
      state.tell(es.roots.createFailed);
    }
  };
  return (
    <Ask title={es.templates.newRoot} confirm={es.templates.confirmCreate} run={create} close={close}>
      <Labelled label={es.roots.name}>
        <Box testID="new-root-name" accessibilityLabel={es.roots.name} value={name} onChangeText={setName} autoFocus onSubmitEditing={create} />
      </Labelled>
    </Ask>
  );
}
