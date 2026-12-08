---
source: https://github.com/angular/angular/blob/v22.3.2/adev/src/content/guide/components/advanced-configuration.md, /packages/core/src/metadata/schema.ts, /adev/src/content/reference/errors/NG8001.md, NG8002.md
date: 2026-12-08
---

# Angular CUSTOM_ELEMENTS_SCHEMA

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at tag v22.3.2. Excerpts below are verbatim; only the headings and the line references are added.

## Guide: custom element schemas

(lines 33-50 of the source file)

~~~~~
## Custom element schemas

By default, Angular throws an error when it encounters an unknown HTML element. You can
disable this behavior for a component by including `CUSTOM_ELEMENTS_SCHEMA` in the `schemas`
property in your component metadata.

```angular-ts
import {Component, CUSTOM_ELEMENTS_SCHEMA} from '@angular/core';

@Component({
  ...,
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  template: '<some-unknown-component />'
})
export class ComponentWithCustomElements { }
```

Angular also provides `NO_ERRORS_SCHEMA`, which allows any element and any property.
~~~~~

## API: schema.ts

(lines 25-34 of the source file)

~~~~~
 * Defines a schema that allows an NgModule to contain the following:
 * - Non-Angular elements named with dash case (`-`).
 * - Element properties named with dash case (`-`).
 * Dash case is the naming convention for custom elements.
 *
 * @publicApi
 */
export const CUSTOM_ELEMENTS_SCHEMA: SchemaMetadata = {
  name: 'custom-elements',
};
~~~~~

## NG8001 Invalid Element

(lines 1-15 of the source file)

~~~~~
# Invalid Element

One or more elements cannot be resolved during compilation because the element is not defined by the HTML spec, or there is no component or directive with such element selector.

HELPFUL: This is the compiler equivalent of a common runtime error `NG0304: '${tagName}' is not a known element: ...`.

## Debugging the error

Use the element name in the error to find the file(s) where the element is being used.

Check that the name and selector are correct.

Make sure that the component is correctly imported inside your NgModule or standalone component, by checking its presence in the `imports` field. If the component is declared in an NgModule (meaning that it is not standalone) make sure that it is exported correctly from it, by checking its presence in the `exports` field.

When using custom elements or web components, ensure that you add [`CUSTOM_ELEMENTS_SCHEMA`](api/core/CUSTOM_ELEMENTS_SCHEMA) to the application module.
~~~~~

## NG8002 Invalid Attribute

(lines 1-15 of the source file)

~~~~~
# Invalid Attribute

<docs-video src="https://www.youtube.com/embed/wfLkB3RsSJM"/>

An attribute or property cannot be resolved during compilation.

This error arises when attempting to bind to a property that does not exist.
Any property binding must correspond to either:

- A native property on the HTML element, or
- An `input()`/`@Input()` property of a component or directive applied to the element.

The runtime error for this is `NG0303: Can't bind to '${propName}' since it isn't a known property of '${tagName}'`.

## Debugging the error
~~~~~
