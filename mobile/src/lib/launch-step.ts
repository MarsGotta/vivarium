// The steps of a screenshot launch (`e2e/steps.ts`), as the screens name them. A normal build holds none of it.
export const useLaunchStep: (name: string, run: (value: string) => void, ready?: boolean) => void =
  process.env.EXPO_PUBLIC_E2E === '1' ? (require('../e2e/steps') as typeof import('../e2e/steps')).useStep : () => undefined;
