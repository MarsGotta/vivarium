// Plain TypeScript, no framework: what the engine tells reaches a view for as long as it is on screen, and no longer.

/** Whoever listens, as Angular's `DestroyRef` tells it: there, or gone. */
interface Listener {
  readonly destroyed: boolean;
  onDestroy(callback: () => void): unknown;
}

/** Has `listener` hear an event of the engine until it goes, which may be before the engine has answered that it can listen. */
export async function listenTo<Told extends readonly unknown[]>(
  listener: Listener,
  subscribe: (handler: (...told: Told) => void) => Promise<() => void>,
  handler: (...told: Told) => void,
): Promise<void> {
  const stop = await subscribe((...told) => {
    if (!listener.destroyed) handler(...told);
  }).catch(() => undefined);
  if (listener.destroyed) stop?.();
  else if (stop) listener.onDestroy(stop);
}
