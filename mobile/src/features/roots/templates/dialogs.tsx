// The windows of the templates (EstadosPlantillas), with the Mac's words: a new name, what cannot be taken back, another tree and
// what a property comes to hold.
import type { HoldsPreview, TemplateView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { BLANK, templateCalled } from '@ui/rules/roots/templates';
import { plainName } from '@ui/rules/roots/properties';
import { useState, type ReactNode } from 'react';
import { Text, View } from 'react-native';

import { usePalette } from '../../../theme/palette';
import { Box, Labelled } from '../../../ui/field';
import { Btn } from '../../../ui/kit';
import { Chips } from '../../../ui/roots-kit';
import { Dialog, Sheet } from '../../../ui/sheet';
import type { Templates } from './use-templates';

function Actions({ confirm, run, cancel, danger, off }: { confirm: string; run: () => void; cancel: () => void; danger?: boolean; off?: boolean }) {
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'flex-end', gap: 8, marginTop: 16 }}>
      <Btn small variant="secondary" label={es.templates.cancel} onPress={cancel} testID="dialog-cancel" />
      <Btn small variant={danger ? 'danger' : 'primary'} label={confirm} disabled={off} onPress={run} testID="dialog-confirm" />
    </View>
  );
}

function Heading({ title, body }: { title: string; body?: string }) {
  const p = usePalette();
  return (
    <>
      <Text accessibilityRole="header" style={{ fontSize: 17, fontWeight: '600', color: p.ink }}>{title}</Text>
      {body ? <Text style={{ marginTop: 6, fontSize: 14, lineHeight: 20, color: p.ink3 }}>{body}</Text> : null}
    </>
  );
}

export function Ask({ title, body, confirm, danger, run, close, children }: { title: string; body?: string; confirm: string; danger?: boolean; run: () => void; close: () => void; children?: ReactNode }) {
  return (
    <Dialog onClose={close} testID="template-dialog">
      <Heading title={title} body={body} />
      {children}
      <Actions confirm={confirm} run={run} cancel={close} danger={danger} />
    </Dialog>
  );
}

export function copyOf(state: Templates, template: TemplateView, to: string): boolean {
  return state.change(() => state.space.copyTemplate(state.work, template.id, to));
}

export function HoldsDialog({ preview, property, holds, template, run, close }: { preview: HoldsPreview; property: string; holds: string; template: TemplateView; run: () => void; close: () => void }) {
  const words = es.templates;
  const kind = es.rootPage.kinds[holds as 'text']?.label ?? holds;
  const written = preview.roots === 1 ? fill(words.writtenOne, { template: template.title }) : fill(words.writtenMany, { count: String(preview.roots), group: template.group });
  const linked = preview.linked ? `${preview.linked === 1 ? words.linkedOne : fill(words.linkedMany, { count: String(preview.linked) })}${words.linkedWhy}` : '';
  const kept = preview.kept ? `${preview.kept === 1 ? words.keptTextOne : fill(words.keptTextMany, { count: String(preview.kept) })}${words.keptTextWhy}` : '';
  return <Ask title={fill(words.holdsTitle, { property, kind })} body={[written, linked, kept].filter(Boolean).join(' ')} confirm={words.confirmHolds} run={run} close={close} />;
}

interface NameProps {
  readonly state: Templates;
  /** The template renamed, or none for a new one. */
  readonly renaming: TemplateView | null;
  /** The template a new one starts with. */
  readonly from: string | null;
  readonly save: (name: string, group: string, from: string | null) => void;
  readonly close: () => void;
  readonly openOne: (id: string | null) => void;
}

function bodyOf(renaming: TemplateView | null): string {
  if (!renaming) return es.templates.newBody;
  if (renaming.uses === 0) return es.templates.renameNone;
  return renaming.uses === 1 ? es.templates.renameOne : fill(es.templates.renameMany, { count: String(renaming.uses) });
}

/** The template that already has that name, «En blanco» among them. */
function calledSo(state: Templates, name: string, but: string | null): { id: string | null; title: string } | null {
  if (!name.trim()) return null;
  if (plainName(name) === plainName(es.templates.blank)) return { id: null, title: es.templates.blank };
  return templateCalled(state.templates, name.trim(), but);
}

/** What it starts as: her words for one renamed, «… 2» for a copy. */
function useFields(state: Templates, renaming: TemplateView | null, first: string | null) {
  const copied = state.templates.find((one) => one.id === first);
  const [name, setName] = useState(renaming?.title ?? (copied ? `${copied.title} 2` : ''));
  const [group, setGroup] = useState(renaming?.group ?? '');
  const [from, setFrom] = useState(first ?? '');
  return { name, setName, group, setGroup, from, setFrom };
}

/** «Nueva plantilla», «Duplicar» and «Renombrar»: the name and the group of the sidebar. */
export function NameSheet({ state, renaming, from: first, save, close, openOne }: NameProps) {
  const p = usePalette();
  const words = es.templates;
  const { name, setName, group, setGroup, from, setFrom } = useFields(state, renaming, first);
  const taken = calledSo(state, name, renaming?.id ?? null);
  const starts = [{ id: '', label: words.nothing }, ...state.templates.filter((one) => one.id !== BLANK).map((one) => ({ id: one.id, label: fill(words.propertiesOf, { name: one.title }) }))];
  return (
    <Sheet onClose={close} testID="name-sheet">
      <Heading title={renaming ? fill(words.renameTitle, { name: renaming.title }) : words.newTitle} body={bodyOf(renaming)} />
      <Labelled label={words.name}>
        <Box testID="template-title" accessibilityLabel={words.name} value={name} onChangeText={setName} autoFocus />
      </Labelled>
      {taken ? (
        <View style={{ marginTop: 6, gap: 4, alignItems: 'flex-start' }}>
          <Text accessibilityRole="alert" style={{ fontSize: 14, color: p.ink }}>{fill(words.repeated, { name: taken.title })}</Text>
          <Btn small variant="secondary" label={fill(words.openRepeated, { name: taken.title })} onPress={() => (close(), openOne(taken.id))} testID="open-repeated" />
        </View>
      ) : null}
      <Labelled label={words.groupLabel} note={words.groupHelp}>
        <Box testID="template-group" accessibilityLabel={words.groupLabel} value={group} onChangeText={setGroup} />
      </Labelled>
      {renaming ? null : (
        <Labelled label={words.startsWith} note={from ? words.copyNote : undefined}>
          <Chips options={starts} value={from} onChange={setFrom} label={words.startsWith} testID="starts" />
        </Labelled>
      )}
      <Actions confirm={renaming ? words.confirmRename : words.confirmCreate} off={!name.trim() || Boolean(taken)} run={() => save(name.trim(), group.trim(), from || null)} cancel={close} />
    </Sheet>
  );
}
