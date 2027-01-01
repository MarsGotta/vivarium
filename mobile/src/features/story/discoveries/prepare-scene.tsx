// In the open «Preparar» card (P5, E171): what changes what each one of the scene would say, or what who reads learns here. The
// rules and the words are the Mac's; it is read only while the card is open.
import { router } from 'expo-router';
import { Fragment } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';
import type { Discoveries, RootCatalogue } from '@engine/bindings';
import { discoveries as copy } from '@ui/copy/discoveries';
import { castNamed, readerScene, sceneOf } from '@ui/rules/story/discoveries-scene';
import { castOf } from '@ui/rules/documents/preparation';

import { openRoot } from '../../../space/routes';
import { useSpace } from '../../../space/space-context';
import { useEngine } from '../../../space/use-fresh';
import { usePalette } from '../../../theme/palette';
import { Link } from './bits';

export function PrepareScene({ work, part, names, catalogue }: { work: string; part: string; names: Parameters<typeof castOf>[0]; catalogue: RootCatalogue | undefined }) {
  const p = usePalette();
  // With larger text the two columns of the Mac's rows would cut words: each goes on its own line.
  const stacked = useWindowDimensions().fontScale > 1.3;
  const { space } = useSpace();
  const read = useEngine<Discoveries | null>(() => {
    try {
      return space ? (JSON.parse(space.discoveries(work)) as Discoveries) : null;
    } catch {
      return null;
    }
  }, [space, work], [part]);
  const at = read?.parts.findIndex((one) => one.id === part) ?? -1;
  if (!read || at < 0) return null;
  const cast = castNamed(catalogue, castOf(names, catalogue).map((root) => root.name));
  const scene = read.readerOnly ? readerScene(read, at) : sceneOf(read, at, cast);
  if (!scene.length) return null;
  return (
    <View testID="prepare-scene" style={{ marginTop: 4 }}>
      {scene.map((section) => (
        <View key={section.title} style={{ marginTop: 8 }}>
          <Text accessibilityRole="header" style={{ paddingBottom: 4, fontSize: 13, fontWeight: '600', color: p.ink, borderBottomWidth: 1, borderBottomColor: p.line }}>{section.title}</Text>
          {section.lines.map((line, index) => (
            <View key={index} style={{ flexDirection: stacked ? 'column' : 'row', columnGap: 10, paddingVertical: 6, borderBottomWidth: 1, borderBottomColor: p.line }}>
              <Text style={{ width: stacked ? undefined : 130, fontSize: 13, lineHeight: 20, color: p.ink3 }}>{line.heading}</Text>
              <View style={{ flex: stacked ? undefined : 1, flexDirection: 'row', flexWrap: 'wrap', columnGap: 6 }}>
                {line.items.map((item, at) => (
                  <Fragment key={at}>
                    {at ? <Text style={{ fontSize: 13, lineHeight: 20, color: p.ink3 }}>·</Text> : null}
                    {item.root ? (
                      <Pressable testID={`scene-root-${item.root}`} accessibilityRole="link" accessibilityLabel={item.text} onPress={() => openRoot(work, item.root!)} hitSlop={{ top: 12, bottom: 12 }}>
                        <Text style={{ fontSize: 14, lineHeight: 20, color: p.ink, textDecorationLine: 'underline', textDecorationStyle: 'dotted', textDecorationColor: p.ink3 }}>{item.text}</Text>
                      </Pressable>
                    ) : (
                      <Text style={{ flexShrink: 1, fontSize: 14, lineHeight: 20, color: p.ink }}>{item.text}</Text>
                    )}
                  </Fragment>
                ))}
              </View>
            </View>
          ))}
        </View>
      ))}
      <Link label={copy.scene.see} onPress={() => router.navigate({ pathname: '/quien-sabe', params: { work } })} testID="see-discoveries" />
    </View>
  );
}
