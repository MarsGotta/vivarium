// The phone's ESLint: the two rules of React's hooks over the app and its editor page. No comment in the product can switch one
// off. The two reads of the engine that take a list of what they depend on are checked like React's own.
import reactHooks from 'eslint-plugin-react-hooks';
import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';

export default defineConfig({
  files: ['src/**/*.{ts,tsx}', 'editor-web/**/*.ts'],
  ignores: ['src/generated/**'],
  languageOptions: { parser: tseslint.parser },
  linterOptions: { noInlineConfig: true },
  plugins: { 'react-hooks': reactHooks },
  rules: {
    'react-hooks/rules-of-hooks': 'error',
    'react-hooks/exhaustive-deps': ['error', { additionalHooks: '^(useRead|useEngine|useRemade)$' }],
  },
});
