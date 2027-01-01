// Whose is what waits on the device for its file (`platform/held-file.ts`): each text says in which space she wrote it.

/** Whether it is of `space`, the one on the device. The first Mac it meets gives it an id, and what she wrote until then has none. */
export const isOf = (held: { readonly space: string | null }, space: string | null): boolean => held.space === null || held.space === space;
