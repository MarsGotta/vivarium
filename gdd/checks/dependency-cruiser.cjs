// The form gate's boundaries for the UI (ui/src). Paths are relative to the repository root.
/** @type {import('dependency-cruiser').IConfiguration} */
module.exports = {
  forbidden: [
    {
      name: 'no-file-system-shell-or-http-plugins',
      comment: 'The UI never reads files, runs processes or talks to the network: it goes through the engine.',
      severity: 'error',
      from: { path: '^ui/src/' },
      to: { path: '@tauri-apps/plugin-(fs|shell|http)' },
    },
    {
      name: 'features-entered-through-index',
      comment: 'From outside every feature, a feature folder is entered only through its index.ts.',
      severity: 'error',
      from: { path: '^ui/src/', pathNot: '(^|/)features/' },
      to: { path: '(^|/)features/[^/]+/', pathNot: '(^|/)features/[^/]+/index\\.ts$' },
    },
    {
      name: 'features-entered-through-index-from-another-feature',
      comment: 'From another feature, a feature folder is entered only through its index.ts.',
      severity: 'error',
      from: { path: '(^|/)features/([^/]+)/' },
      to: { path: '(^|/)features/[^/]+/', pathNot: ['(^|/)features/$2/', '(^|/)features/[^/]+/index\\.ts$'] },
    },
    {
      name: 'plain-copy-and-rules',
      comment: 'The copy, the rules and the editor are read by the phone as they are: plain TypeScript, with nothing of Angular.',
      severity: 'error',
      from: { path: '^ui/src/(copy|rules|editor)/' },
      to: { path: '(^|/)@angular/' },
    },
    {
      name: 'no-unresolvable',
      comment: 'Every import resolves, so a boundary cannot hide behind a path the checker cannot follow.',
      severity: 'error',
      from: { path: '^ui/src/' },
      to: { couldNotResolve: true },
    },
    {
      name: 'no-circular',
      severity: 'error',
      from: { path: '^ui/src/' },
      to: { circular: true },
    },
  ],
  options: {
    doNotFollow: { path: 'node_modules' },
    tsPreCompilationDeps: true,
    combinedDependencies: true,
    enhancedResolveOptions: { exportsFields: ['exports'], conditionNames: ['import', 'require', 'node', 'default', 'types'] },
  },
};
