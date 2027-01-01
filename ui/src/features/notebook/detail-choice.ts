import { ElementRef, Injector, type Signal, type WritableSignal, afterNextRender, computed, inject, linkedSignal } from '@angular/core';
import type { NotebookStore } from '../../state/notebook/notebook.store';
import { rowStep } from './row-walk';

/**
 * Which entry of a page has its detail at the right: the one asked for from outside, or the one she pressed, and at first
 * the first of the list. The cross closes it and the keyboard goes back to its row; the list never moves.
 */
export function detailChoice(shown: Signal<readonly string[]>, known: Signal<readonly string[]>, store: NotebookStore) {
  const host = inject<ElementRef<HTMLElement>>(ElementRef);
  const injector = inject(Injector);
  const focus = (selector: string): void => {
    afterNextRender(() => host.nativeElement.querySelector<HTMLElement>(selector)?.focus(), { injector });
  };
  /** The entry being edited, when it is one of this page. */
  const asked = computed(() => {
    const id = store.selected();
    return id !== null && known().includes(id) ? id : null;
  });
  const shut = linkedSignal<string | null, boolean>({ source: asked, computation: (id, previous) => id === null && (previous?.value ?? false) });
  const chosen = lastChosen(asked, shown);
  const openId = computed(() => {
    const [closed, last, edited] = [shut(), chosen(), asked()];
    return edited ?? (closed ? null : last);
  });
  const show = (id: string | null): void => {
    store.select(null);
    shut.set(false);
    chosen.set(id);
  };
  return {
    openId,
    show,
    /** One asked for from outside: its row may be far down the list, so it is brought into sight. */
    reveal(id: string): void {
      show(id);
      afterNextRender(() => host.nativeElement.querySelector(`.head[data-entry="${CSS.escape(id)}"]`)?.scrollIntoView({ block: 'nearest' }), { injector });
    },
    /** A press on a row: the keyboard stays on it. */
    pick(id: string, event: Event): void {
      (event.currentTarget as HTMLElement).focus();
      show(id);
    },
    /** Its form takes the place of what was read. */
    edit(id: string): void {
      show(id);
      store.select(id);
      focus('.entry-title-field');
    },
    close(): void {
      const id = openId();
      store.select(null);
      shut.set(true);
      if (id !== null) focus(`.head[data-entry="${CSS.escape(id)}"]`);
    },
    walk: (event: KeyboardEvent): void => walkRows(host.nativeElement, event),
  };
}

/** The arrows go from row to row; Enter presses the one they are on. */
function walkRows(page: HTMLElement, event: KeyboardEvent): void {
  const heads = [...page.querySelectorAll<HTMLElement>('.rows .head')];
  const to = rowStep(event.key, heads.indexOf(event.target as HTMLElement), heads.length);
  if (to === null) return;
  event.preventDefault();
  heads[to]?.focus();
}

/** The entry asked for; else the one that was there while the list still shows it, else its first. */
function lastChosen(asked: Signal<string | null>, shown: Signal<readonly string[]>): WritableSignal<string | null> {
  return linkedSignal<{ asked: string | null; shown: readonly string[] }, string | null>({
    source: () => ({ asked: asked(), shown: shown() }),
    computation: (now, previous) => {
      const before = previous?.value ?? null;
      return now.asked ?? (before !== null && now.shown.includes(before) ? before : now.shown[0] ?? null);
    },
  });
}
