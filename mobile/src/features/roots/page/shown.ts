// What the page of a root has open beside it: a sheet on the iPhone, the column at the right on the iPad.

/** The file a new label goes to, and the other end of it, none while she has not chosen it. */
export interface Ends {
  readonly file: string;
  readonly other: string | null;
}

export type Shown =
  | { readonly kind: 'property'; readonly name: string }
  | { readonly kind: 'add' }
  | { readonly kind: 'switch' }
  | { readonly kind: 'connection'; readonly id: string }
  | { readonly kind: 'connect'; readonly ends: Ends }
  | null;
