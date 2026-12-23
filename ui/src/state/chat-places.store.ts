import { computed, inject, Injectable, linkedSignal } from '@angular/core';
import { es, fill } from '../copy/es';
import type { ChatPlace } from '../engine/bindings';
import { linkedPlace, type WorkIds } from '../rules/chat-places';
import { documentName } from '../rules/outline-views';
import { WorkStore } from './work.store';

/** What could not be shown, said under the answer that pointed at it. */
interface Notice {
  turnId: string;
  text: string;
}

/** The places of the work an answer points at, and taking her to one. */
@Injectable({ providedIn: 'root' })
export class ChatPlacesStore {
  private readonly work = inject(WorkStore);
  private readonly ids = computed<WorkIds>(() => {
    const work = this.work.work();
    const catalogue = this.work.roots.catalogue;
    return new Map([
      ...(catalogue.hasValue() ? catalogue.value().roots : []).map((root) => [root.id, 'root'] as const),
      ...(work?.nodes ?? []).filter((node) => !node.headless).map((node) => [node.id, 'branch'] as const),
      ...(work?.documents ?? []).map((document) => [document.id, 'document'] as const),
    ]);
  });
  readonly notice = linkedSignal<Notice | null>(() => {
    this.work.servedWork();
    return null;
  });

  /** What she calls the place: the app's own word for a document of the work. */
  label(place: ChatPlace): string {
    const documents = this.work.work()?.documents;
    const kind = documents?.find((document) => document.id === place.id)?.kind;
    return kind ? documentName(documents, kind) : place.label;
  }

  /** `byItself` when her question asked for it and she has clicked nothing. */
  open(turnId: string, place: ChatPlace, byItself = false): void {
    const work = this.work.work();
    if (!work) return;
    this.notice.set(null);
    const label = this.label(place);
    const say = (text: string): void => this.notice.set({ turnId, text: fill(text, { label }) });
    if (!this.ids().has(place.id)) return say(es.chat.places.gone);
    this.work.openRequest.set({ passage: place, byItself, missed: () => say(es.chat.places.moved) });
  }

  /** A link of an answer: it opens the root or the part it names, and any other link does nothing. */
  openLink(turnId: string, href: string): void {
    const found = linkedPlace(href, this.ids());
    if (!found) return;
    const work = this.work.work();
    const catalogue = this.work.roots.catalogue;
    const label = work?.nodes.find((node) => node.id === found.id)?.label
      ?? (catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === found.id)?.name : undefined) ?? '';
    this.open(turnId, { ...found, label, quote: null });
  }
}
