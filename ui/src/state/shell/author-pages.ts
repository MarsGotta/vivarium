import { Injectable, computed, inject, signal } from '@angular/core';
import type { SpaceDocument } from '../../engine/bindings';
import { CloudStore } from '../cloud/cloud.store';
import { PracticeStore } from '../voice/practice.store';
import { type RulesPage, RulesStore } from '../voice/rules.store';
import { VoiceStore } from '../voice/voice.store';

/**
 * The author's own pages: Tu voz, with Preferencias and Topes under it, and the practice guide with its log. One of them
 * stands in the window at a time, so opening one closes the others, and leaving them for the library closes them all.
 * The guide saves what was typed before it closes; when that save fails it stays, with its notice, and nothing moves.
 */
@Injectable({ providedIn: 'root' })
export class AuthorPages {
  private readonly voice = inject(VoiceStore);
  private readonly practice = inject(PracticeStore);
  private readonly rules = inject(RulesStore);
  private readonly cloud = inject(CloudStore);

  /** Whether one of the pages is open. */
  readonly open = computed(() => this.voice.open() || this.practice.open() || this.rules.open() || this.cloud.open());
  private readonly taken = signal(0);
  /** Counts each time a page is asked onto the screen: what stood over the writing of a work goes then. */
  readonly arrivals = this.taken.asReadonly();

  /** Tu voz, on its own: the guide and the pages under Tu voz give way to it. */
  async showVoice(): Promise<boolean> {
    if (!await this.leaveGuide()) return false;
    this.rules.hide();
    this.cloud.hide();
    this.arrive();
    await this.voice.show();
    return true;
  }

  /** The practice guide, or its log: Tu voz and the pages under it give way to it. */
  async showPractice(document: SpaceDocument = 'practiceGuide'): Promise<boolean> {
    this.arrive();
    if (!await this.practice.show(document)) return false;
    this.cloud.hide();
    this.rules.hide();
    this.voice.hide();
    return true;
  }

  /** Preferencias or Topes, which belong to Tu voz: the guide gives way, and Tu voz stays under them when it was open. */
  async showRules(page: RulesPage): Promise<boolean> {
    if (!await this.leaveGuide()) return false;
    this.cloud.hide();
    this.arrive();
    await this.rules.show(page);
    return true;
  }

  /** «Copia en la nube», on its own. */
  async showCloud(): Promise<boolean> {
    if (!await this.leaveGuide()) return false;
    this.rules.hide();
    this.voice.hide();
    this.arrive();
    this.cloud.show();
    return true;
  }

  /** Closes every page, the guide first, saving what was typed; the answer says whether they all closed. */
  async closeAll(): Promise<boolean> {
    if (!await this.leaveGuide()) return false;
    this.rules.hide();
    this.voice.hide();
    this.cloud.hide();
    return true;
  }

  /** The author space changed: every page belongs to the folder it left and closes, the guide without writing anywhere. */
  dropAll(): void {
    this.practice.drop();
    this.cloud.hide();
    this.rules.hide();
    this.voice.hide();
  }

  private arrive(): void {
    this.taken.update((times) => times + 1);
  }

  private async leaveGuide(): Promise<boolean> {
    return !this.practice.open() || this.practice.hide();
  }
}
