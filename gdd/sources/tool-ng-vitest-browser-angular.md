---
source: https://registry.npmjs.org/vitest-browser-angular (README of 0.5.1; repository github.com/vitest-community/vitest-browser-angular)
date: 2026-12-08
---

# vitest-browser-angular 0.5.1: setup with the Angular CLI builder or Analog

Retrieved 2026-12-08 by npm registry API; the readme field is copied verbatim and truncated where marked. Community package.

## README (start; truncated before the Zone.js section)

(lines 1-89 of the source file)

~~~~~
# vitest-browser-angular

This community package renders Angular components in [Vitest Browser Mode](https://vitest.dev/guide/browser).

```ts
import { Component, input } from '@angular/core';
import { expect, test } from 'vitest';
import { render } from 'vitest-browser-angular';

@Component({
  selector: 'app-hello-world',
  template: '<h1>Hello, {{ name() }}!</h1>',
})
export class HelloWorld {
  name = input.required<string>();
}

test('renders name', async () => {
  const { locator } = await render(HelloWorld, {
    inputs: {
      name: 'World',
    },
  });

  await expect.element(locator).toHaveTextContent('Hello, World!');
});
```

## Setup

There are currently two ways to set up Vitest for Angular:

- Analog's [`vitest-angular` plugin](https://analogjs.org/docs/features/testing/vitest) _(community)_.
- Angular CLI's [`unit-test` builder](https://angular.dev/guide/testing#configuration) _(official)_.

While Angular CLI's `unit-test` builder is the official way to set up Vitest for Angular, it has some [limitations](https://analogjs.org/docs/features/testing/overview#angular-support-for-vitest). Analog's `vitest-angular` plugin provides more Vitest features and greater flexibility.

### Setup with Analog Plugin

1. Set up Vitest

```sh
npm add -D @analogjs/platform vitest-browser-angular

ng g @analogjs/platform:setup-vitest
```

2. Activate browser mode in the generated Vitest configuration by following the [browser mode configuration instructions](https://vitest.dev/guide/browser/#configuration).

### Setup with Angular CLI

1. Configure your Angular project to use the `@angular/build:unit-test` builder, and add the browsers of your choice.

```json
{
  ...,
  "projects": {
    "my-app": {
      ...,
      "architect": {
        "test": {
          "builder": "@angular/build:unit-test",
          "options": {
            "browsers": ["Chromium", "Firefox", "Webkit"]
          }
        }
      }
    }
  }
}
```

_Since Angular v21, Vitest is the default runner so you don't need to set the `runner` option._

2. Install the browser provider of your choice using `ng add`

```sh
# With Playwright
ng add @vitest/browser-playwright

# or with WebdriverIO
ng add @vitest/browser-webdriverio
```

3. Add the `vitest-browser-angular` package to your project.

```sh
npm add -D vitest-browser-angular
```
~~~~~
