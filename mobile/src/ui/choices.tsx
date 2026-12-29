// One of a few, said with what each means (MovilLibre «Cómo sale»): rows with a radio, the chosen one filled.
import { Pressable, Text, View } from 'react-native';

import { usePalette } from '../theme/palette';
import { Icon } from './Icon';

export interface Choice {
  readonly id: string;
  readonly label: string;
  readonly note?: string;
}

export function Choices({ choices, value, onPick, testID }: { choices: readonly Choice[]; value: string; onPick: (id: string) => void; testID: string }) {
  const p = usePalette();
  return (
    <View testID={testID} accessibilityRole="radiogroup" style={{ borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
      {choices.map((choice, at) => {
        const on = choice.id === value;
        return (
          <Pressable
            key={choice.id}
            testID={`${testID}-${choice.id}`}
            accessibilityRole="radio"
            accessibilityState={{ checked: on }}
            accessibilityLabel={[choice.label, choice.note].filter(Boolean).join(', ')}
            onPress={() => onPick(choice.id)}
            style={{ flexDirection: 'row', gap: 12, minHeight: 44, paddingVertical: 11, paddingHorizontal: 14, borderTopWidth: at ? 1 : 0, borderTopColor: p.line }}
          >
            <View style={{ width: 20, height: 20, marginTop: 1, borderRadius: 10, borderWidth: on ? 6 : 2, borderColor: on ? p.moss : p.ink3 }} />
            <View style={{ flex: 1 }}>
              <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{choice.label}</Text>
              {choice.note ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{choice.note}</Text> : null}
            </View>
          </Pressable>
        );
      })}
    </View>
  );
}

/** What may go with it or not: rows with a box that is ticked. */
export function Checks({ checks, onToggle, testID }: { checks: readonly (Choice & { readonly on: boolean })[]; onToggle: (id: string) => void; testID: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ borderRadius: 12, borderWidth: 1, borderColor: p.line, backgroundColor: p.raised }}>
      {checks.map((check, at) => (
        <Pressable
          key={check.id}
          testID={`${testID}-${check.id}`}
          accessibilityRole="checkbox"
          accessibilityState={{ checked: check.on }}
          accessibilityLabel={[check.label, check.note].filter(Boolean).join(', ')}
          onPress={() => onToggle(check.id)}
          style={{ flexDirection: 'row', gap: 12, minHeight: 44, paddingVertical: 11, paddingHorizontal: 14, borderTopWidth: at ? 1 : 0, borderTopColor: p.line }}
        >
          <View style={{ width: 20, height: 20, marginTop: 1, borderRadius: 5, borderWidth: check.on ? 0 : 2, borderColor: p.ink3, backgroundColor: check.on ? p.moss : 'transparent', alignItems: 'center', justifyContent: 'center' }}>
            {check.on ? <Icon name="check" size={14} color={p.paper} /> : null}
          </View>
          <View style={{ flex: 1 }}>
            <Text style={{ fontSize: 17, lineHeight: 22, color: p.ink }}>{check.label}</Text>
            {check.note ? <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink3 }}>{check.note}</Text> : null}
          </View>
        </Pressable>
      ))}
    </View>
  );
}
