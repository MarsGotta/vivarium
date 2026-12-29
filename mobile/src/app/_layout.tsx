import { Literata_400Regular } from '@expo-google-fonts/literata/400Regular';
import { Literata_500Medium } from '@expo-google-fonts/literata/500Medium';
import { Literata_600SemiBold } from '@expo-google-fonts/literata/600SemiBold';
import { Literata_400Regular_Italic } from '@expo-google-fonts/literata/400Regular_Italic';
import { Literata_500Medium_Italic } from '@expo-google-fonts/literata/500Medium_Italic';
import '@kimen/react-native/locales/es';
import { setLocale } from '@kimen/react-native/locale';
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { tokens as spinner } from '@kimen/react-native/theme/onmars/ki-spinner';
import { useFonts } from 'expo-font';
import { Stack } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { useMemo } from 'react';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { CloudProvider } from '../lib/cloud-provider';
import { AiProvider } from '../lib/ai-context';
import { HubProvider } from '../lib/hub-context';
import { LookProvider } from '../lib/look-context';
import { RecordedErrors } from '../lib/record-boundary';
import { SearchProvider } from '../lib/search-provider';
import { SpaceProvider } from '../lib/space-context';
import { SyncProvider } from '../lib/sync-context';
import { HeldNotesWriter } from '../notes/use-notes';
import { ConflictSheet } from '../screens/ConflictSheet';
import { paletteFor, useScheme } from '../theme/palette';
import { selectVivariumTheme, vivariumGroup } from '../theme/vivarium-theme';

setLocale('es');

export default function Layout() {
  const [loaded] = useFonts({ Literata_400Regular, Literata_500Medium, Literata_600SemiBold, Literata_400Regular_Italic, Literata_500Medium_Italic });
  const scheme = useScheme();
  // iOS asks each screen for the colour of its bar, and a screen left to itself follows the system, not the theme she chose.
  const bar = scheme === 'dark' ? 'light' : 'dark';
  // The groups of every Kimen component the screens use, in Vivarium's colours.
  const groups = useMemo(() => [button, icon, progress, spinner].map(vivariumGroup), []);
  if (!loaded) return null;
  return (
    <RecordedErrors>
    <SafeAreaProvider>
      <KimenThemeProvider theme={selectVivariumTheme} groups={groups}>
        <SpaceProvider>
          <CloudProvider>
          <HubProvider>
          <SyncProvider>
          <AiProvider>
          <LookProvider>
          <SearchProvider>
          <StatusBar style={bar} />
          <Stack screenOptions={{ headerShown: false, statusBarStyle: bar, contentStyle: { backgroundColor: paletteFor(scheme).window }, animation: 'fade' }} />
          {process.env.EXPO_PUBLIC_E2E === '1' ? <E2eLaunch /> : null}
          <ConflictSheet />
              <HeldNotesWriter />
          </SearchProvider>
          </LookProvider>
          </AiProvider>
          </SyncProvider>
          </HubProvider>
          </CloudProvider>
        </SpaceProvider>
      </KimenThemeProvider>
    </SafeAreaProvider>
    </RecordedErrors>
  );
}

// The screenshots' launch hook: it exists only in a build made with EXPO_PUBLIC_E2E=1, and a normal build holds none of it.
const E2eLaunch = process.env.EXPO_PUBLIC_E2E === '1' ? (require('../e2e/launch') as typeof import('../e2e/launch')).E2eLaunch : () => null;
