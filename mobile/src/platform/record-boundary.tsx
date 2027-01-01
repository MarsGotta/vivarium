// Notes a screen that could not be drawn and lets the error go on as it would have: nothing of what she sees changes.
import { Component, type ReactNode } from 'react';

import { unexpected } from '@ui/engine/trouble';
import { noteTrouble } from './record';

export class RecordedErrors extends Component<{ children: ReactNode }, { failed: { error: unknown } | null }> {
  state: { failed: { error: unknown } | null } = { failed: null };

  static getDerivedStateFromError(error: unknown) {
    noteTrouble(unexpected('render', error));
    return { failed: { error } };
  }

  render() {
    if (this.state.failed) throw this.state.failed.error;
    return this.props.children;
  }
}
