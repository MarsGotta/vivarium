// What the screen did not expect: Angular hands every error here, and those no code caught in the window or in a promise.
import { ErrorHandler, Injectable } from '@angular/core';
import { client } from '../engine/client';
import { unexpected } from '../engine/trouble';

@Injectable()
export class RecordingErrorHandler extends ErrorHandler {
  override handleError(error: unknown): void {
    client.noteTrouble(unexpected('error', error));
    super.handleError(error);
  }
}
