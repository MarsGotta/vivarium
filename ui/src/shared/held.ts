import { type Resource, type Signal, linkedSignal } from '@angular/core';

/**
 * What `resource` last read of one thing, the one `of` names, kept while it is read again: a screen drawn from it is not taken
 * down and made anew at each change, which would lose the scroll and where the keys are. Undefined while another thing is read
 * for the first time, and when a reading failed.
 */
export function held<T>(resource: Resource<T>, of: () => unknown): Signal<T | undefined> {
  return linkedSignal<{ of: unknown; read: T | undefined; failed: boolean }, T | undefined>({
    source: () => ({ of: of(), read: resource.hasValue() ? resource.value() : undefined, failed: resource.status() === 'error' }),
    computation: (now, previous) => {
      if (now.read !== undefined || now.failed) return now.read;
      return previous && previous.source.of === now.of ? previous.value : undefined;
    },
  });
}
