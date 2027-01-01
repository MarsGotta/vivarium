import { DestroyRef, Injectable, Injector, type Signal, computed, effect, inject, signal, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { HandedForm } from '../../engine/client/shell';
import { Engine } from '../../engine/engine.service';
import { SpaceStore } from './space.store';

/** Where a form is: how the question on closing names it, the way back to it, and how it is kept when the app keeps it unsent. */
export interface HeldPlace {
  readonly name: string;
  readonly show?: () => unknown;
  readonly keep?: () => Promise<unknown>;
}

interface Held {
  readonly value: unknown;
  /** What the form held when she opened it: with the same words in it, nothing of hers would be lost. */
  readonly begun: unknown;
  readonly place: HeldPlace;
  /** Whether it is a form of the window of Ajustes, which the main one holds for it. */
  readonly ofSettings?: boolean;
}

const same = (a: unknown, b: unknown): boolean =>
  typeof a === 'string' && typeof b === 'string' ? a.trim() === b.trim() : JSON.stringify(a) === JSON.stringify(b);

/**
 * What she has typed in the forms that have a «Guardar» of their own, kept outside their screens for as long as the app is open. A
 * screen is taken away whenever she goes elsewhere: the words stay here, under the form and the work they are for, and are in it when
 * she comes back. Saving or cancelling lets them go. Closing the app with any of them left asks first.
 */
@Injectable({ providedIn: 'root' })
export class HeldForms {
  private readonly space = inject(SpaceStore);
  private readonly engine = inject(Engine);
  private readonly injector = inject(Injector);
  private readonly held = signal<ReadonlyMap<string, Held>>(new Map());
  /** What the question on closing names, or null while it is not asked. */
  readonly asking = signal<readonly string[] | null>(null);
  /** The forms she typed in, by their key, the last one she typed in first. */
  private readonly unfinished = computed(() => [...this.held()].filter(([, form]) => !same(form.value, form.begun)).reverse());

  /** Two spaces can have a work, or a form, of the same name. */
  inSpace(key: string): string {
    const status = this.space.status();
    return `${status?.kind === 'space' ? status.path : ''}|${key}`;
  }

  read(key: string): Held | undefined {
    return this.held().get(this.inSpace(key));
  }

  write(key: string, form: Held): void {
    const name = this.inSpace(key);
    this.held.update((held) => new Map([...held].filter(([other]) => other !== name)).set(name, form));
  }

  drop(key: string): void {
    const name = this.inSpace(key);
    if (this.held().has(name)) this.held.update((held) => new Map([...held].filter(([other]) => other !== name)));
  }

  /**
   * For what answers later: changes the form `key` names now, in the space it is of now, though she is in another by then. A space
   * that has been moved takes its forms along, and the change goes with them.
   */
  answering<T>(key: string): (change: (value: T) => T) => void {
    const then = this.inSpace(key);
    return (change) => {
      const name = this.held().has(then) ? then : this.inSpace(key);
      const form = this.held().get(name);
      if (form) this.held.update((held) => new Map(held).set(name, { ...form, value: change(form.value as T) }));
    };
  }

  /** Whether she typed something in the form that is neither saved nor cancelled. */
  typed(key: string): boolean {
    const form = this.read(key);
    return form !== undefined && !same(form.value, form.begun);
  }

  /** The rest of the key of the form she typed in last, among those whose key starts so; none when there is no such form. */
  lastOf(start: string): string | null {
    const from = this.inSpace(start);
    return this.unfinished().find(([key]) => key.startsWith(from))?.[0].slice(from.length) ?? null;
  }

  /** Reads how the space stands once it may be in another folder: what is half filled in goes on being of it. */
  async followSpace(): Promise<void> {
    const before = this.inSpace('');
    await this.space.load();
    const now = this.inSpace('');
    this.held.update((held) => new Map([...held].map(([key, form]) => [key.startsWith(before) ? `${now}${key.slice(before.length)}` : key, form])));
  }

  /** The text `from` of a work has the place `to` now: what is half filled in about it goes with it. */
  followText(work: string, from: string, to: string): void {
    const [before, now] = [`/${work}/${from}`, `/${work}/${to}`];
    this.held.update((held) => new Map([...held].map(([key, form]) => [key.replace(before, () => now), form])));
  }

  /** Keeps the forms the app has its own way to keep unsent, and says whether nothing typed is left. */
  async settle(): Promise<boolean> {
    for (const [key, { place }] of this.unfinished()) {
      if (place.keep && await place.keep().then(() => true, () => false)) this.held.update((held) => new Map([...held].filter(([other]) => other !== key)));
    }
    return this.unfinished().length === 0;
  }

  /**
   * Asks whether to close with what is not saved: on the form she typed in last or, with `text`, on the open text, which could not be
   * saved either.
   */
  ask(text = false): void {
    const left = this.unfinished();
    this.asking.set([...(text ? [es.unsaved.where.text] : []), ...new Set(left.map(([, { place }]) => place.name))]);
    const [key, form] = left[0] ?? [];
    if (!text && key?.startsWith(this.inSpace(''))) void form?.place.show?.();
  }

  /** In the main window: holds what is left half filled in the window of Ajustes, which closes on its own, and gives it back. */
  holdForSettings(): void {
    const place = (name: string): HeldPlace => ({ name, show: () => this.engine.openSettings() });
    const others = (): [string, Held][] => [...this.held()].filter(([, form]) => !form.ofSettings);
    void this.engine.onSettingsForms((forms) => this.held.set(new Map([
      ...others(), ...forms.map(({ key, name, value, begun }): [string, Held] => [key, { value, begun, place: place(name), ofSettings: true }]),
    ]))).catch(() => undefined);
    void this.engine.onSettingsFormsAsked(() => void this.engine.returnSettingsForms(this.handed(true))).catch(() => undefined);
  }

  /** In the window of Ajustes: takes back what was left in it, and tells the main one of all that is half filled from then on. */
  async shareAsSettings(): Promise<void> {
    await this.engine.onSettingsFormsReturned((forms) => {
      this.held.set(new Map([...forms.map(({ key, name, value, begun }): [string, Held] => [key, { value, begun, place: { name } }]), ...this.held()]));
      effect(() => {
        const left = this.handed(false);
        untracked(() => void this.engine.settingsForms(left));
      }, { injector: this.injector });
    });
    await this.engine.askSettingsForms();
  }

  private handed(ofSettings: boolean): HandedForm[] {
    return this.unfinished().filter(([, form]) => Boolean(form.ofSettings) === ofSettings).reverse()
      .map(([key, { value, begun, place }]) => ({ key, name: place.name, value, begun }));
  }
}

/** The state of a form, which outlives its screen. It reads as the signal it takes the place of. */
export interface HeldForm<T> extends Signal<T> {
  /** She opened the form: it holds what is saved, and nothing of hers yet. */
  begin(value: T): void;
  /** What it held when she opened it. */
  begun(): T;
  /** Whether she typed something in it that is neither saved nor cancelled. */
  typed(): boolean;
  set(value: T): void;
  /** It was saved or cancelled. */
  drop(): void;
}

/**
 * The state of the form `key` names, which says the work and the thing it is about. `empty` is the form closed, or with nothing in it.
 * Use it in place of a component's own signal for anything she types and has to save herself.
 */
export function heldForm<T>(key: () => string, place: () => HeldPlace, empty: T): HeldForm<T> {
  const forms = inject(HeldForms);
  // A form she opened and did not type in is not kept: the next time it starts again from what is saved.
  inject(DestroyRef).onDestroy(() => {
    if (!forms.typed(key())) forms.drop(key());
  });
  const begun = (): T => (forms.read(key())?.begun as T | undefined) ?? empty;
  return Object.assign(computed(() => (forms.read(key())?.value as T | undefined) ?? empty), {
    begin: (value: T) => forms.write(key(), { value, begun: value, place: place() }),
    begun,
    typed: () => forms.typed(key()),
    set: (value: T) => (same(value, empty) && same(begun(), empty) ? forms.drop(key()) : forms.write(key(), { value, begun: begun(), place: place() })),
    drop: () => forms.drop(key()),
  });
}
