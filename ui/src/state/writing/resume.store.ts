import { Injectable, inject, signal } from '@angular/core';
import type { Follow, WhereWeAre } from '../../engine/bindings';
import { EditorSessionStore } from './editor-session.store';

/** What opening the work offers to pick up, until the author follows it or chooses a branch. */
export interface Resuming {
  /** "Dónde estamos", when the work has it. */
  whereWeAre: WhereWeAre | null;
  /** The branch the editor shows below, where the author last wrote, when the work has one. */
  follow: Follow | null;
  /** What moment it was when the work was opened, in seconds since 1970. */
  now: number;
}

/** Where the author left off in the open work, offered until she follows it, writes or goes elsewhere. */
@Injectable({ providedIn: 'root' })
export class ResumeStore {
  private readonly session = inject(EditorSessionStore);
  private readonly offer = signal<Resuming | null>(null);
  readonly offered = this.offer.asReadonly();
  private readonly hidden = signal(false);
  /** The author put «Dónde estamos» away for now: nothing is written, and the next opening of the work shows it again. */
  readonly whereWeAreHidden = this.hidden.asReadonly();

  constructor() {
    // She started writing: the cursor stays where it is.
    this.session.standBeside({ edited: () => this.end() });
  }

  /** A work has just been opened, with what it has to offer. */
  begin(resume: Resuming): void {
    this.hidden.set(false);
    this.offer.set(resume.whereWeAre || resume.follow ? resume : null);
  }

  /** Hides «Dónde estamos» for the open work; the offer to follow the thread stays. */
  hideWhereWeAre(): void {
    this.hidden.set(true);
  }

  /** The author followed the thread: the offer ends, and the cursor goes to the end of the branch, where they left off. */
  follow(): void {
    this.offer.set(null);
    this.session.focusText();
  }

  /** The offer ends: she placed the cursor in the text, or something else took its place. */
  end(): void {
    this.offer.set(null);
  }
}
