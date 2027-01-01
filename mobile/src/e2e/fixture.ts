// The invented author space the screenshots start from. This module is reached only through `process.env.EXPO_PUBLIC_E2E === '1'`
// in `space/space.ts`, so a normal build neither contains it nor the fixture's text.
import fixture from '../generated/space-fixture.json';

export const files: Readonly<Record<string, string>> = fixture.files;
