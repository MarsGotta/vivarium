// A text, a list and one option among those written (P6): the three that hold words.
import type { PropertyValueView } from '@engine/bindings';
import { es } from '@ui/copy/es';
import { useState } from 'react';
import { View } from 'react-native';

import { rootPageWords as phone } from '../../../copy/copy';
import { SavedText } from '../../../ui/field';
import { Group, Row } from '../../../ui/kit';
import { usePalette } from '../../../theme/palette';
import { moved, Sortable } from '../../../ui/sortable';
import { SwipeRow } from '../../../ui/swipe-row';

export interface EditorProps {
  readonly label: string;
  readonly value: PropertyValueView;
  readonly say: (words: string[]) => void;
}

export function TextEditor({ label, value, say, placeholder, readOnly }: EditorProps & { placeholder?: string; readOnly?: boolean }) {
  return <SavedText testID="value-text" label={label} written={value.words.join('\n')} save={(text) => say([text])} placeholder={placeholder} readOnly={readOnly} multiline bare />;
}

/** One thing a line, ordered by hand; the last row writes a new one. */
export function ListEditor({ label, value, say }: EditorProps) {
  const [fresh, setFresh] = useState(false);
  const lines = value.words.filter((line) => line !== '');
  const shown = fresh ? [...lines, ''] : lines;
  const write = (index: number, text: string) => {
    setFresh(false);
    say(shown.map((line, at) => (at === index ? text : line)).filter((line) => line !== ''));
  };
  return (
    <View style={{ gap: 6 }}>
      <Sortable
        items={shown.map((line, index) => ({ line, index }))}
        keyOf={(item) => `${item.index}:${item.line}`}
        move={(from, to) => say(moved(lines, from, to))}
        handle={es.templates.drag}
        always
        draw={(item, index) => (
          <SwipeRow action={phone.remove} onPress={() => say(shown.filter((_, at) => at !== index && at < lines.length))} testID={`line-remove-${index}`}>
            <SavedText testID={`line-${index}`} label={`${label} ${index + 1}`} written={item.line} save={(text) => write(index, text)} autoFocus={fresh && item.line === ''} bare />
          </SwipeRow>
        )}
      />
      <Group>
        <Row title={es.rootPage.properties.another} onPress={() => setFresh(true)} testID="list-another" />
      </Group>
    </View>
  );
}

/** A radio list; the last row edits the options, one a line. */
export function OptionEditor({ value, say, options, editOptions }: EditorProps & { options: readonly string[]; editOptions: (options: string[]) => void }) {
  const [editing, setEditing] = useState(false);
  const chosen = value.words[0] ?? '';
  const all = chosen && !options.includes(chosen) ? [...options, chosen] : options;
  return (
    <View style={{ gap: 6 }}>
      <Group testID="value-options">
        {all.map((option) => (
          <Row key={option} leading={<Radio on={option === chosen} />} title={option} current={option === chosen} onPress={() => say([option === chosen ? '' : option])} testID={`option-${option}`} />
        ))}
        <Row title={es.rootPage.properties.editOptions} onPress={() => setEditing(!editing)} testID="edit-options" />
      </Group>
      {editing ? (
        <SavedText testID="options-text" label={es.rootPage.properties.options} written={options.join('\n')} save={(text) => editOptions(text.split('\n').map((line) => line.trim()).filter(Boolean))} multiline autoFocus />
      ) : null}
    </View>
  );
}

function Radio({ on }: { on: boolean }) {
  const p = usePalette();
  return <View style={{ width: 22, height: 22, borderRadius: 11, borderWidth: on ? 7 : 1.5, borderColor: on ? p.moss : p.ink3, backgroundColor: p.raised }} />;
}
