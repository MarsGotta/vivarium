const app = {
  displayName: 'app',
  preset: '@react-native/jest-preset',
  setupFilesAfterEnv: ['<rootDir>/jest/unmount.js'],
  testPathIgnorePatterns: ['/node_modules/', '/ios/', '/native/', '/__tests__/editor/'],
  // The desktop's plain rules and copy (`ui/src/rules`, `ui/src/copy`), shared as they are.
  moduleNameMapper: { '^@ui/(.*)$': '<rootDir>/../ui/src/$1' },
  // Kimen ships ES modules: Babel transforms it with React Native (the package's README), also under pnpm's folders.
  transformIgnorePatterns: [
    'node_modules/(?!(?:\\.pnpm/[^/]+/node_modules/)?((jest-)?react-native|@react-native(-community)?|@kimen/react-native|expo/virtual)/)',
  ],
};

// The desktop's editor, run in a DOM as the WebView gives it (jsdom). Plain TypeScript: no React Native preset.
const editor = {
  displayName: 'editor',
  testEnvironment: 'jsdom',
  testMatch: ['<rootDir>/__tests__/editor/**/*.test.ts'],
  transform: { '\\.[jt]sx?$': ['babel-jest', { presets: ['babel-preset-expo'] }] },
  setupFiles: ['<rootDir>/__tests__/editor/dom-setup.ts'],
};

module.exports = { projects: [app, editor] };
