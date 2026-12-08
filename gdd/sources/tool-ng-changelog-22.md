---
source: https://github.com/angular/angular/blob/main/CHANGELOG.md
date: 2026-12-08
---

# Angular 22.0.0 release notes: breaking changes

Retrieved 2026-12-08 by raw file download (curl) of the maintainer-published source at branch main. Excerpts below are verbatim; only the headings and the line references are added.

## 22.0.0 breaking changes

(lines 1582-1622 of the source file)

~~~~~
<a name="22.0.0"></a>
# 22.0.0 (2026-06-03)

[Blog post "Announcing Angular v22"](https://goo.gle/angular-v22-blog).

## Breaking Changes
### compiler
- This change will trigger the `nullishCoalescingNotNullable` and `optionalChainNotNullable` diagnostics on exisiting projects.
  You might want to disable those 2 diagnotiscs in your `tsconfig` temporarily.
- data prefixed attribute no-longer bind inputs nor outputs.
- The compiler will throw when there a when inputs, outputs or model are binding to the same input/outputs.
- `in` variables will throw in template expressions.
### compiler-cli
- Elements with multiple matching selectors will now throw at compile time.
### core
- The second arguement of appRef.bootstrap does not accept `any` anymore. Make sure the element you pass is not nullable.
- * TypeScript versions older than 6.0 are no longer supported.
- Leave animations are no longer limited to the element being removed.
- Component with undefined `changeDetection` property are now `OnPush` by default. Specify `changeDetection: ChangeDetectionStrategy.Eager` to keep the previous behavior.
- change AnimationCallbackEvent.animationComplete signature
- `ChangeDetectorRef.checkNoChanges` was removed. In tests use `fixture.detectChanges()` instead.
- `createNgModuleRef` was removed, use `createNgModule` instead
- `ComponentFactoryResolver` and `ComponentFactory` are no longer available. Pass the component class directly to APIs that previously required a factory, such as `ViewContainerRef.createComponent` or use the standalone `createComponentFunction`.
- `ComponentFactoryResolver` and `ComponentFactory` are no longer available. Pass the component class directly to APIs that previously required a factory, such as `ViewContainerRef.createComponent` or use the standalone `createComponent` function.
### forms
- `min` and `max` validation rules no longer support
  string values. Bound values must be numbers or null.
### http
- Use the `HttpXhrBackend` with `provideHttpClient(withXhr)` if you want to keep supporting upload progress reports.
### platform-browser
- This removes styles when they appear to no longer be used by an associated `host`. However other DOM on the page may still be affected by those styles if not leveraging `ViewEncapsulation.Emulated` or if those styles are used by elements outside of Angular, potentially causing other DOM to appear unstyled.
- Hammer.js integration has been removed. Use your own implementation.
### router
- The return type for `TitleStrategy.getResolvedTitleForRoute`
  was previously 'any' while the actual return type could only be either `string`
  or `undefined`. The return type now reflects the possible values correctly.
  Code that reads the value may need to be adjusted.
  
  (cherry picked from commit ad37f52c1212164c51ffcc533067af05c2c33c89)
- The `currentSnapshot` parameter in `CanMatchFn` and the `canMatch` method of the `CanMatch` interface is now required. While this was already the behavior of the Router at runtime, existing class implementations of `CanMatch` must now include the third argument to satisfy the interface.
- paramsInheritanceStrategy now defaults to 'always'
~~~~~

## Latest entries in the file

(lines 19-30 of the source file)

~~~~~
<a name="22.4.0-next.0"></a>
# 22.4.0-next.0 (2026-12-01)
### compiler
| Commit | Type | Description |
| -- | -- | -- |
| [63dc1ff9a7](https://github.com/angular/angular/commit/63dc1ff9a7a8bf5b88873cc13b960f3f41878ea9) | fix | update type signatures for partial compilation functions |

<!-- CHANGELOG SPLIT MARKER -->

<a name="22.3.2"></a>
# 22.3.2 (2026-12-01)
### animations
~~~~~
