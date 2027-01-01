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

import { CloudProvider } from '../features/cloud/cloud-provider';
import { AiProvider } from '../features/team/ai-context';
import { HubProvider } from '../features/phone/hub-context';
import { LeavingKeeper } from '../space/leaving';
import { LookProvider } from '../features/settings/look-provider';
import { RecordedErrors } from '../platform/record-boundary';
import { SearchProvider } from '../features/search/search-provider';
import { SpaceProvider } from '../space/space-context';
import { SyncProvider } from '../features/phone/sync-context';
import { HeldNotesWriter } from '../features/notebook/notes/use-notes';
import { ConflictSheet } from '../features/phone/ConflictSheet';
import { PROSE_FACES } from '../theme/faces';
import { paletteFor, useScheme } from '../theme/palette';
import { selectVivariumTheme, vivariumGroup } from '../theme/vivarium-theme';

setLocale('es');

export default function Layout() {
  const [loaded] = useFonts(PROSE_FACES);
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
          <Stack
            screenOptions={({ route }) => ({
              headerShown: false,
              statusBarStyle: bar,
              contentStyle: { backgroundColor: paletteFor(scheme).window },
              animation: 'fade',
              // The welcome may be under the shell, and a swipe back to it would take the writing screen away with what she typed last.
              gestureEnabled: route.name !== '(shell)',
            })}
          />
          {process.env.EXPO_PUBLIC_E2E === '1' ? <E2eLaunch /> : null}
          <ConflictSheet />
          <HeldNotesWriter />
          <LeavingKeeper />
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
