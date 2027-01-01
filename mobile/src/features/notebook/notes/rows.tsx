// The lines of Notas (iPhoneNotas, iPadNotas): the title, the day and a line of the text, the sign of a kept conversation. A
// line slides to the left to «Quitar», which VoiceOver offers among the actions of the line.
import { useRef, useState, type ComponentRef } from 'react';
import { Pressable, ScrollView, Text, View } from 'react-native';
import { notes as copy } from '@ui/copy/notes';
import type { NoteRow } from '@ui/rules/notebook/notes';

import { useLaunchStep } from '../../../platform/launch-step';
import { usePalette } from '../../../theme/palette';
import { Icon } from '../../../ui/Icon';

export interface Line extends NoteRow {
  /** The file cannot be read. */
  readonly unreadable?: boolean;
}

const SLIDE = 96;

/** What VoiceOver reads of a line: its title, its day and its kind. */
export const spoken = (line: Line): string => [line.title || copy.untitled, line.day, line.talk ? copy.talk : null, line.line].filter(Boolean).join(', ');

function Words({ line }: { line: Line }) {
  const p = usePalette();
  return (
    <>
      <Text numberOfLines={2} style={{ fontSize: 17, lineHeight: 22, fontWeight: '600', color: p.ink }}>{line.title || line.line}</Text>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 2 }}>
        {line.talk ? <Icon name="messages-square" size={15} color={p.ink3} /> : null}
        {line.day ? <Text style={{ fontSize: 14, lineHeight: 19, color: p.ink3 }}>{`${line.day} ·`}</Text> : null}
        <Text numberOfLines={1} style={{ flex: 1, fontSize: 14, lineHeight: 19, color: p.ink3 }}>{line.line}</Text>
      </View>
    </>
  );
}

export function NoteLine({ line, first, current, grouped, onOpen, onRemove }: { line: Line; first: boolean; current: boolean; /** Whether it stands in the phone's group, or in the iPad's column. */ grouped: boolean; onOpen: () => void; onRemove?: () => void }) {
  const p = usePalette();
  const [width, setWidth] = useState(0);
  const scroll = useRef<ComponentRef<typeof ScrollView>>(null);
  const ground = grouped ? p.raised : p.paper;
  useLaunchStep(`swipe-${line.key}`, () => scroll.current?.scrollTo({ x: SLIDE, animated: false }), width > 0);
  const chosen = current ? { borderRadius: 12, borderWidth: 1, borderColor: p.line2, backgroundColor: p.raised } : null;
  const body = (
    <Pressable
      testID={`note-${line.key}`}
      accessibilityRole="button"
      accessibilityLabel={spoken(line)}
      accessibilityState={{ selected: current }}
      accessibilityActions={onRemove ? [{ name: 'remove', label: copy.remove }] : undefined}
      onAccessibilityAction={(event) => event.nativeEvent.actionName === 'remove' && onRemove?.()}
      onPress={onOpen}
      style={[{ width: width || undefined, paddingVertical: 11, paddingHorizontal: 16, backgroundColor: ground }, chosen]}
    >
      <Words line={line} />
    </Pressable>
  );
  return (
    <View onLayout={(event) => setWidth(event.nativeEvent.layout.width)}>
      {first || current ? null : <View style={{ height: 1, marginLeft: grouped ? 16 : 0, backgroundColor: p.line }} />}
      {/* Only once the line's width is known: laid out before, inside what slides, its text would not end in «…». */}
      {onRemove && width > 0 ? (
        <ScrollView ref={scroll} horizontal bounces={false} showsHorizontalScrollIndicator={false} snapToOffsets={[0, SLIDE]} decelerationRate="fast" keyboardShouldPersistTaps="handled">
          {body}
          <Pressable
            testID={`remove-${line.key}`}
            accessibilityRole="button"
            accessibilityLabel={copy.remove}
            onPress={() => {
              scroll.current?.scrollTo({ x: 0, animated: false });
              onRemove();
            }}
            style={{ width: SLIDE, alignItems: 'center', justifyContent: 'center', backgroundColor: p.del }}
          >
            <Text style={{ fontSize: 17, color: p.paper }}>{copy.remove}</Text>
          </Pressable>
        </ScrollView>
      ) : (
        body
      )}
    </View>
  );
}
