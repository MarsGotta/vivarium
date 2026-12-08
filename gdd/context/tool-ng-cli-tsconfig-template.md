---
source: https://github.com/angular/angular-cli/blob/v22.3.0/packages/schematics/angular/workspace/files/tsconfig.json.template
date: 2026-12-08
---

# Angular CLI 22.3.0: tsconfig.json generated for a new workspace

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at tag v22.3.0. Excerpts below are verbatim; only the headings and the line references are added.

## Template

(lines 1-26 of the source file)

~~~~~
/* To learn more about Typescript configuration file: https://www.typescriptlang.org/docs/handbook/tsconfig-json.html. */
/* To learn more about Angular compiler options: https://angular.dev/reference/configs/angular-compiler-options. */
{
  "compileOnSave": false,
  "compilerOptions": {<% if (strict) { %>
    "noImplicitOverride": true,
    "noPropertyAccessFromIndexSignature": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,<% } else { %>
    "strict": false,<% } %>
    "skipLibCheck": true,
    "isolatedModules": true,
    "experimentalDecorators": true,
    "importHelpers": true,
    "target": "ES2022",
    "module": "preserve"
  },
  "angularCompilerOptions": {
    "enableI18nLegacyMessageIdFormat": false<% if (strict) { %>,
    "strictInjectionParameters": true,
    "strictInputAccessModifiers": true<% } else { %>,
    "strictTemplates": false<% } %>
  },
  "files": []
}

~~~~~
