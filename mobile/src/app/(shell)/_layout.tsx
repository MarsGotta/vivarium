// The shell: four tabs at the bottom in a narrow window, the 320 point sidebar in a wide one. The window's width decides. Both are one
// navigator in one place: the sidebar is a column beside it and the tab bar its own bar, so a window that crosses the breakpoint (Split
// View, Slide Over, Stage Manager, an iPhone turned on its side) keeps every screen mounted, and the writing screen keeps its editor with
// what she typed and has not saved yet, her selection and her undo history.
import { Tabs, router, useSegments } from 'expo-router';
import { useEffect } from 'react';
import { View, useWindowDimensions } from 'react-native';

import { useSpace } from '../../lib/space-context';
import { shellFor } from '../../model/layout';
import { sidebarMode } from '../../model/shell';
import { SidebarBranches } from '../../screens/Branches';
import { SidebarNotebook } from '../../screens/Cuaderno';
import { SidebarRoots } from '../../screens/Roots';
import { PhoneTabBar, type TabName } from '../../shell/phone';
import { Sidebar } from '../../shell/wide';
import { paletteFor, useScheme } from '../../theme/palette';

const TAB_OF: Readonly<Record<string, TabName>> = { ramas: 'ramas', raices: 'raices', cuaderno: 'cuaderno', tu: 'tu', biblioteca: 'tu', escribir: 'ramas', ajustes: 'tu', decisiones: 'cuaderno', entregas: 'cuaderno', metricas: 'cuaderno', voz: 'tu', raiz: 'raices', mapa: 'raices', cronologia: 'raices', canon: 'raices', tipo: 'raices', documento: 'ramas' };

/** Screens the iPhone pushes over the tabs (from Raíces, the Cuaderno, Tú, Ajustes and the work's documents): their boards draw a back link and no tab bar. */
const PUSHED: ReadonlySet<string> = new Set(['raiz', 'mapa', 'cronologia', 'canon', 'tipo', 'decisiones', 'entregas', 'metricas', 'voz', 'documento', 'ajustes']);

function lastSegment(segments: readonly string[]): string {
  return segments[segments.length - 1] ?? 'ramas';
}

export default function ShellLayout() {
  const { width } = useWindowDimensions();
  const wide = shellFor(width) === 'sidebar';
  const here = lastSegment(useSegments());
  const { reading, freshen } = useSpace();
  const scheme = useScheme();
  const mode = wide ? sidebarMode(here) : null;
  useEffect(() => freshen?.(), [here, freshen]);
  // The iPad has no «Tú» tab: its menu is the foot of the sidebar.
  useEffect(() => {
    if (wide && here === 'tu') router.replace('/ramas');
  }, [wide, here]);
  return (
    <View style={{ flex: 1, flexDirection: 'row', backgroundColor: paletteFor(scheme).window }}>
      {mode ? (
        <Sidebar mode={mode} author={reading?.author ?? ''} onMode={(next) => router.navigate(`/${next}`)}>
          {mode === 'ramas' ? <SidebarBranches /> : null}
          {mode === 'cuaderno' ? <SidebarNotebook current={here} /> : null}
          {mode === 'raices' ? <SidebarRoots /> : null}
        </Sidebar>
      ) : null}
      <View style={{ flex: 1, minWidth: 0 }}>
        <Tabs
          screenOptions={{ headerShown: false, sceneStyle: { backgroundColor: paletteFor(scheme).window } }}
          tabBar={(props) => {
            const route = props.state.routes[props.state.index]?.name ?? 'ramas';
            // The iPad's sidebar stands in for the tabs. Writing a part takes the whole screen: its board draws no tabs.
            if (wide || route === 'escribir' || PUSHED.has(route)) return null;
            return <PhoneTabBar current={TAB_OF[route] ?? 'ramas'} onSelect={(tab) => router.navigate(`/${tab}`)} />;
          }}
        >
          <Tabs.Screen name="ramas" />
          <Tabs.Screen name="raices" />
          <Tabs.Screen name="cuaderno" />
          <Tabs.Screen name="tu" />
          <Tabs.Screen name="biblioteca" options={{ href: null }} />
          <Tabs.Screen name="escribir" options={{ href: null }} />
          <Tabs.Screen name="ajustes" options={{ href: null }} />
          <Tabs.Screen name="decisiones" options={{ href: null }} />
          <Tabs.Screen name="entregas" options={{ href: null }} />
          <Tabs.Screen name="metricas" options={{ href: null }} />
          <Tabs.Screen name="voz" options={{ href: null }} />
          <Tabs.Screen name="raiz" options={{ href: null }} />
          <Tabs.Screen name="mapa" options={{ href: null }} />
          <Tabs.Screen name="cronologia" options={{ href: null }} />
          <Tabs.Screen name="canon" options={{ href: null }} />
          <Tabs.Screen name="tipo" options={{ href: null }} />
          <Tabs.Screen name="documento" options={{ href: null }} />
        </Tabs>
      </View>
    </View>
  );
}
