// The bar on the keyboard under a note (iPhoneNota, «Dar forma»): Insertar, Negrita, Cursiva, Lista and Dictar, the three of
// the middle pressed when the words she is on already are so.
import { Pressable, View } from 'react-native';
import { es } from '@ui/copy/es';

import { write } from '../model/copy';
import { usePalette } from '../theme/palette';
import { Icon } from '../ui/Icon';
import { useInsets } from '../ui/insets';

export type NoteTool = 'insert' | 'bold' | 'italic' | 'list' | 'dictate';

const TOOLS: readonly { id: NoteTool; icon: string; label: string }[] = [
  { id: 'insert', icon: 'plus', label: write.tools.insert },
  { id: 'bold', icon: 'bold', label: es.editor.bold },
  { id: 'italic', icon: 'italic', label: es.editor.italic },
  { id: 'list', icon: 'list', label: es.insert.blocks.bullet.label },
  { id: 'dictate', icon: 'mic', label: write.tools.dictate },
];

/** `only` leaves out what the words written in have nowhere to take. */
export function NoteBar({ keyboard, marks, onTool, only }: { keyboard: boolean; marks: Readonly<Record<'bold' | 'italic' | 'list', boolean>>; onTool: (tool: NoteTool) => void; only?: readonly NoteTool[] }) {
  const p = usePalette();
  const insets = useInsets();
  return (
    <View
      testID="note-bar"
      accessibilityRole="toolbar"
      accessibilityLabel={write.toolbar}
      style={{ flexDirection: 'row', justifyContent: 'space-between', paddingTop: 6, paddingHorizontal: 10, paddingBottom: keyboard ? 6 : Math.max(insets.bottom, 6), borderTopWidth: 1, borderTopColor: p.line, backgroundColor: p.panel }}
    >
      {TOOLS.filter((tool) => !only || only.includes(tool.id)).map((tool) => {
        const on = tool.id === 'bold' || tool.id === 'italic' || tool.id === 'list' ? marks[tool.id] : false;
        return (
          <Pressable
            key={tool.id}
            testID={`note-tool-${tool.id}`}
            accessibilityRole="button"
            accessibilityLabel={tool.label}
            accessibilityState={{ selected: on }}
            // The keyboard stays up while a tool is pressed: the text keeps its caret and its selection.
            onPress={() => onTool(tool.id)}
            style={{ width: 44, height: 44, borderRadius: 22, alignItems: 'center', justifyContent: 'center', backgroundColor: on ? p.mossTint : 'transparent' }}
          >
            <Icon name={tool.icon} size={22} color={on ? p.mossInk : p.ink2} />
          </Pressable>
        );
      })}
    </View>
  );
}
