// The words she was at in the conversation (E82): the panel and the whole screen are two lists of the same turns, of two widths, so
// what is kept is the turn at the top and how far into it, not a number of points.

export class ChatPlace {
  /** The turn at the top of the last list she scrolled, how far past its top, and whether she was at the end. */
  private at: { turn: string | null; delta: number; end: boolean } = { turn: null, delta: 0, end: false };

  /** A list being drawn: its turns say where they are, and it is moved to her place once the turn she was at is laid. */
  list(scrollTo: (y: number) => void, scrollToEnd: () => void) {
    const tops = new Map<string, number>();
    let settled = false;
    const kept = this.at;
    return {
      laid: (turn: string, top: number): void => {
        tops.set(turn, top);
        if (settled) return;
        if (kept.end) scrollToEnd();
        else if (turn === kept.turn) {
          settled = true;
          scrollTo(top + kept.delta);
        }
      },
      scrolled: (y: number, shown: number, content: number): void => {
        settled = true;
        let turn: string | null = null;
        let top = 0;
        for (const [id, at] of tops) {
          if (at <= y && at >= top) {
            turn = id;
            top = at;
          }
        }
        this.at = { turn, delta: y - top, end: content > shown && y + shown >= content - 8 };
      },
    };
  }
}

export type ChatList = ReturnType<ChatPlace['list']>;
