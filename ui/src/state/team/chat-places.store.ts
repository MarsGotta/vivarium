import { computed, inject, Injectable, linkedSignal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { ChatPlace } from '../../engine/bindings';
import { linkedPlace, type WorkIds } from '../../rules/team/chat-places';
import { documentName } from '../../rules/documents/outline-views';
import { RootCatalogueStore } from '../roots/root-catalogue.store';
import { WorkStore } from '../writing/work.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What could not be shown, said under the answer that pointed at it. */
interface Notice {
  turnId: string;
  text: string;
}

/** The places of the work an answer points at, and taking her to one. */
@Injectable({ providedIn: 'root' })
export class ChatPlacesStore {
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly ids = computed<WorkIds>(() => {
    const work = this.openWork.work();
    const catalogue = this.rootList.catalogue;
    return new Map([
      ...(catalogue.hasValue() ? catalogue.value().roots : []).map((root) => [root.id, 'root'] as const),
      ...(work?.nodes ?? []).filter((node) => !node.headless).map((node) => [node.id, 'branch'] as const),
      ...(work?.documents ?? []).map((document) => [document.id, 'document'] as const),
    ]);
  });
  readonly notice = linkedSignal<Notice | null>(() => {
    this.openWork.servedWork();
    return null;
  });

  /** What she calls the place: the app's own word for a document of the work. */
  label(place: ChatPlace): string {
    const documents = this.openWork.work()?.documents;
    const kind = documents?.find((document) => document.id === place.id)?.kind;
    return kind ? documentName(documents, kind) : place.label;
  }

  /** `byItself` when her question asked for it and she has clicked nothing. */
  open(turnId: string, place: ChatPlace, byItself = false): void {
    const work = this.openWork.work();
    if (!work) return;
    this.notice.set(null);
    const label = this.label(place);
    const say = (text: string): void => this.notice.set({ turnId, text: fill(text, { label }) });
    if (!this.ids().has(place.id)) return say(es.chat.places.gone);
    this.work.askPlace({ passage: place, byItself, missed: () => say(es.chat.places.moved) });
  }

  /** A link of an answer: it opens the root or the part it names, and any other link does nothing. */
  openLink(turnId: string, href: string): void {
    const found = linkedPlace(href, this.ids());
    if (!found) return;
    const work = this.openWork.work();
    const catalogue = this.rootList.catalogue;
    const label = work?.nodes.find((node) => node.id === found.id)?.label
      ?? (catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === found.id)?.name : undefined) ?? '';
    this.open(turnId, { ...found, label, quote: null });
  }
}
