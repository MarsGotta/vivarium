---
source: "https://angular.dev/guide/zoneless (raw: https://github.com/angular/angular/blob/v22.3.2/adev/src/content/guide/zoneless.md)"
date: 2026-12-08
---

# Angular zoneless: what schedules change detection

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at tag v22.3.2. Excerpts below are verbatim; only the headings and the line references are added.

## Enabling zoneless

(lines 12-15 of the source file)

~~~~~
## Enabling Zoneless in an application

Zoneless is the default in Angular v21+ so you do not need to do anything to enable it. You should verify that `provideZoneChangeDetection` is not used anywhere to override the default configuration.

~~~~~

## Requirements for zoneless compatibility

(lines 45-63 of the source file)

~~~~~
## Requirements for Zoneless compatibility

Angular relies on notifications from core APIs in order to determine when to run change detection and on which views.
These notifications include:

- `ChangeDetectorRef.markForCheck` (called automatically by `AsyncPipe`)
- `ComponentRef.setInput`
- Updating a signal that's read in a template
- Bound host or template listeners callbacks
- Attaching a view that was marked dirty by one of the above

### `OnPush`-compatible components

One way to ensure that a component is using the correct notification mechanisms from above is to
use [ChangeDetectionStrategy.OnPush](/best-practices/skipping-subtrees#using-onpush).

The `OnPush` change detection strategy is not required, but it is a recommended step towards zoneless compatibility for application components. It is not always possible for library components to use `ChangeDetectionStrategy.OnPush`.
When a library component is a host for user-components which might use `ChangeDetectionStrategy.Eager`, it cannot use `OnPush` because that would prevent the child component from being refreshed if it is not `OnPush` compatible and relies on ZoneJS to trigger change detection. Components can use the `Eager` strategy as long as they notify Angular when change detection needs to run (calling `markForCheck`, using signals, `AsyncPipe`, etc.).
Being a host for a user component means using an API such as `ViewContainerRef.createComponent` and not just hosting a portion of a template from a user component (i.e. content projection or using a template ref input).
~~~~~
