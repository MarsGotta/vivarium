// The shell: four tabs at the bottom in a narrow window, the 320 point sidebar in a wide one. The window's width decides.
import { Redirect, Slot, Tabs, router, useSegments } from 'expo-router';
import { View, useWindowDimensions } from 'react-native';

import { useSpace } from '../../lib/space-context';
import { shellFor } from '../../model/layout';
import { SidebarBranches } from '../../screens/Branches';
import { SidebarNotebook } from '../../screens/Cuaderno';
import { SidebarRoots } from '../../screens/Roots';
import { PhoneTabBar, type TabName } from '../../shell/phone';
import { Sidebar, type Mode } from '../../shell/wide';
import { paletteFor, useScheme } from '../../theme/palette';

const TAB_OF: Readonly<Record<string, TabName>> = { ramas: 'ramas', raices: 'raices', cuaderno: 'cuaderno', tu: 'tu', biblioteca: 'tu', escribir: 'ramas', ajustes: 'tu', decisiones: 'cuaderno', entregas: 'cuaderno', metricas: 'cuaderno', voz: 'tu', raiz: 'raices', mapa: 'raices', cronologia: 'raices', canon: 'raices', tipo: 'raices', documento: 'ramas' };

/** Screens the iPhone pushes over the tabs (from Raíces, the Cuaderno, Tú and the work's documents): their boards draw a back link and no tab bar. */
const ROOTS_MODE: ReadonlySet<string> = new Set(['raices', 'raiz', 'mapa', 'cronologia', 'canon', 'tipo']);
const PUSHED: ReadonlySet<string> = new Set(['raiz', 'mapa', 'cronologia', 'canon', 'tipo', 'decisiones', 'entregas', 'metricas', 'voz', 'documento']);

function lastSegment(segments: readonly string[]): string {
  return segments[segments.length - 1] ?? 'ramas';
}

function PhoneShell() {
  const scheme = useScheme();
  return (
    <Tabs
      screenOptions={{ headerShown: false, sceneStyle: { backgroundColor: paletteFor(scheme).window } }}
      tabBar={(props) => {
        const route = props.state.routes[props.state.index]?.name ?? 'ramas';
        // Writing a part takes the whole screen: its board draws no tabs, and the toolbar sits on the keyboard.
        if (route === 'escribir' || PUSHED.has(route)) return null;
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
  );
}

function SidebarShell() {
  const segments = useSegments();
  const here = lastSegment(segments);
  const { reading } = useSpace();
  const scheme = useScheme();
  // The iPad has no «Tú» tab: its menu is the foot of the sidebar.
  if (here === 'tu') return <Redirect href="/ramas" />;
  // The library, Ajustes, Tu voz and the work's documents are whole pages, as their boards draw them, with no sidebar.
  if (here === 'biblioteca' || here === 'ajustes' || here === 'voz' || here === 'documento') return <Slot />;
  // Writing a part is read in Ramas: the sidebar keeps the tree beside the text.
  const mode: Mode = ROOTS_MODE.has(here) ? 'raices' : here === 'cuaderno' || here === 'decisiones' || here === 'entregas' || here === 'metricas' ? 'cuaderno' : 'ramas';
  return (
    <View style={{ flex: 1, flexDirection: 'row', backgroundColor: paletteFor(scheme).paper }}>
      <Sidebar mode={mode} author={reading?.author ?? ''} onMode={(next) => router.navigate(`/${next}`)}>
        {mode === 'ramas' ? <SidebarBranches /> : null}
        {mode === 'cuaderno' ? <SidebarNotebook current={here} /> : null}
        {mode === 'raices' ? <SidebarRoots /> : null}
      </Sidebar>
      <Slot />
    </View>
  );
}

export default function ShellLayout() {
  const { width } = useWindowDimensions();
  return shellFor(width) === 'sidebar' ? <SidebarShell /> : <PhoneShell />;
}
