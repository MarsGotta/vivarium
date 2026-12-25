import { Injectable } from '@angular/core';

/** The words at the top of the conversation: which piece of it, and how far into it. */
export interface ReadingSpot {
  readonly conversation: string;
  readonly piece: number;
  readonly within: number;
}

/** Where her caret is in what she is writing. */
export interface CaretSpot {
  readonly text: string;
  readonly start: number;
  readonly end: number;
}

/** Where she is in the open conversation, for the place that shows it next: the panel, the whole window or the card of focus mode. */
@Injectable({ providedIn: 'root' })
export class ChatSpot {
  /** None while she is at the end. */
  reading: ReadingSpot | null = null;
  caret: CaretSpot | null = null;
}
