// The shell: four tabs at the bottom in a narrow window, the 320 point sidebar in a wide one. The window's width decides. Both are one
// navigator in one place: the sidebar is a column beside it and the tab bar its own bar, so a window that crosses the breakpoint (Split
// View, Slide Over, Stage Manager, an iPhone turned on its side) keeps every screen mounted, and the writing screen keeps its editor with
// what she typed and has not saved yet, her selection and her undo history.
import { barView } from '@ui/rules/cloud/cloud';
import { Tabs, router, useSegments } from 'expo-router';
import { useEffect, useMemo, useState } from 'react';
import { View, useWindowDimensions } from 'react-native';

import { useCloud } from '../../features/cloud/cloud-context';
import { useSpace } from '../../space/space-context';
import { useFollowWork } from '../../space/use-follow-work';
import { useNarrative } from '../../space/use-narrative';
import { rowWord } from '../../features/cloud/cloud-model';
import { ArrivalNotice } from '../../features/writing/arrivals';
import { shellFor } from '../../platform/layout';
import { chooseSidebar, modeAfter, phoneTab, showsTabs, sidebarShown, type SideChoice } from '../../shell/shell';
import { SidebarBranches } from '../../features/tree/Branches';
import { SidebarNotebook } from '../../features/notebook/Cuaderno';
import { SidebarRoots } from '../../features/roots/Roots';
import { SideTreePages } from '../../features/tree/TreePages';
import { WaitingWords } from '../../features/writing/WaitingWords';
import { OverFoot } from '../../ui/foot';
import { PhoneTabBar } from '../../shell/tab-bar';
import { SideProvider } from '../../ui/side';
import { Sidebar, type Mode } from '../../shell/sidebar';
import { paletteFor, useScheme } from '../../theme/palette';
import { AfterPaint, SidebarGaps } from '../../ui/skeletons';

function lastSegment(segments: readonly string[]): string {
  return segments[segments.length - 1] ?? 'ramas';
}

/** The sidebar's tab: the one she chose, until a route that belongs to another opens. The pages of the Árbol change none. */
function useMode(here: string): [Mode, (mode: Mode) => void] {
  const [held, setHeld] = useState<{ readonly at: string; readonly mode: Mode }>(() => ({ at: here, mode: modeAfter('ramas', here) }));
  const now = held.at === here ? held : { at: here, mode: modeAfter(held.mode, here) };
  if (now !== held) setHeld(now);
  return [now.mode, (mode) => setHeld({ at: here, mode })];
}

export default function ShellLayout() {
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const here = lastSegment(useSegments());
  const { reading, current, freshen } = useSpace();
  const scheme = useScheme();
  const { status } = useCloud();
  const [mode, setMode] = useMode(here);
  const [choice, setChoice] = useState<SideChoice>({});
  // Asked only where the answer changes the sidebar.
  const story = useNarrative(here === 'metricas' ? (current?.id ?? '') : '');
  const shown = wide && sidebarShown(here, choice, story);
  const side = useMemo(() => ({ here, shown, show: () => setChoice((was) => chooseSidebar(was, here, true, story)) }), [here, shown, story]);
  useEffect(() => freshen?.(), [here, freshen]);
  useFollowWork(here, wide);
  // The iPad has no «Tú» tab: its menu is the foot of the sidebar.
  useEffect(() => {
    if (wide && here === 'tu') router.replace('/ramas');
  }, [wide, here]);
  return (
    <SideProvider value={side}>
      <View style={{ flex: 1, flexDirection: 'row', backgroundColor: paletteFor(scheme).window }}>
        {shown ? (
          <Sidebar
            title={current?.title ?? ''}
            author={reading?.author ?? ''}
            tree={<SideTreePages />}
            mode={mode}
            onMode={setMode}
            onHide={() => setChoice((was) => chooseSidebar(was, here, false, story))}
            cloud={{ icon: barView(status)?.icon ?? 'cloud', word: rowWord(status).word }}
          >
            {mode === 'ramas' ? <SidebarBranches /> : null}
            {mode === 'raices' ? (
              <AfterPaint gaps={<SidebarGaps />}>
                <SidebarRoots />
              </AfterPaint>
            ) : null}
            {mode === 'cuaderno' ? <SidebarNotebook current={here} /> : null}
          </Sidebar>
        ) : null}
        <View style={{ flex: 1, minWidth: 0 }}>
          <Tabs
            backBehavior="history"
            screenOptions={{ headerShown: false, sceneStyle: { backgroundColor: paletteFor(scheme).window } }}
            tabBar={(props) => {
              const route = props.state.routes[props.state.index]?.name ?? 'ramas';
              // The iPad's sidebar stands in for the tabs.
              if (wide || !showsTabs(route)) return null;
              return <PhoneTabBar dot={rowWord(status).warns ? 'tu' : undefined} current={phoneTab(route)} onSelect={(tab) => router.navigate(`/${tab}`)} />;
            }}
          >
            <Tabs.Screen name="ramas" />
            <Tabs.Screen name="raices" />
            <Tabs.Screen name="cuaderno" />
            <Tabs.Screen name="tu" />
            <Tabs.Screen name="biblioteca" options={{ href: null }} />
            <Tabs.Screen name="escribir" options={{ href: null }} />
            <Tabs.Screen name="ajustes" options={{ href: null }} />
            <Tabs.Screen name="ajustes-arbol" options={{ href: null }} />
            <Tabs.Screen name="decisiones" options={{ href: null }} />
            <Tabs.Screen name="revisiones" options={{ href: null }} />
            <Tabs.Screen name="notas" options={{ href: null }} />
            <Tabs.Screen name="entregas" options={{ href: null }} />
            <Tabs.Screen name="metricas" options={{ href: null }} />
            <Tabs.Screen name="voz" options={{ href: null }} />
            <Tabs.Screen name="raiz" options={{ href: null }} />
            <Tabs.Screen name="mapa" options={{ href: null }} />
            <Tabs.Screen name="cronologia" options={{ href: null }} />
            <Tabs.Screen name="quien-sabe" options={{ href: null }} />
            <Tabs.Screen name="canon" options={{ href: null }} />
            <Tabs.Screen name="tipo" options={{ href: null }} />
            <Tabs.Screen name="documento" options={{ href: null }} />
            <Tabs.Screen name="buscar" options={{ href: null }} />
            <Tabs.Screen name="copia" options={{ href: null }} />
            <Tabs.Screen name="plantillas" options={{ href: null }} />
          </Tabs>
          <OverFoot>
            <WaitingWords />
            <ArrivalNotice />
          </OverFoot>
        </View>
      </View>
    </SideProvider>
  );
}
