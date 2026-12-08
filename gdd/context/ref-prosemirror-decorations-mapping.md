---
source: https://prosemirror.net/docs/ref/
date: 2026-12-08
---

# ProseMirror reference manual: Decorations (prosemirror-view) and Position Mapping (prosemirror-transform) — verbatim excerpts

Fetched from https://prosemirror.net/docs/ref/ on 2026-12-08 (HTML converted to text; blank lines removed, wording unchanged). Current npm versions on the same date: prosemirror-view 1.44.2, prosemirror-transform 1.12.8, both MIT (see ref-tiptap-npm-versions.md).

## Decorations (prosemirror-view)

```
Decorations
Decorations make it possible to influence the way the document is
drawn, without actually changing the document.
    class
    Decoration
Decoration objects can be provided to the view through the
decorations prop. They come in
several variants—see the static members of this class for details.
  from: number
The start position of the decoration.
  to: number
The end position. Will be the same as from for widget
decorations.
  spec: any
The spec provided when creating this decoration. Can be useful
if you've stored extra information in that object.
  static widget(pos: number, 
[...]
  static inline(from: number, 
to: number, 
attrs: DecorationAttrs, 
spec⁠?: Object
) → Decoration
Creates an inline decoration, which adds the given attributes to
each inline node between from and to.
  spec
  inclusiveStart⁠?: boolean
Determines how the left side of the decoration is
mapped when content is
inserted directly at that position. By default, the decoration
won't include the new content, but you can set this to true
to make it inclusive.
  inclusiveEnd⁠?: boolean
Determines how the right side of the decoration is mapped.
See
inclusiveStart.
  [string]: any
Specs may have arbitrary additional properties.
  static node(from: number, 
to: number, 
attrs: DecorationAttrs, 
spec⁠?: any
) → Decoration
Creates a node decoration. from and to should point precisely
before and after a node in the document. That node, and only that
node, will receive the given attributes.
    type
    DecorationAttrs
A set of attributes to add to a decorated node. Most properties
simply directly correspond to DOM attributes of the same name,
which will be set to the property's value. These are exceptions:
  nodeName⁠?: string
When non-null, the target node is wrapped in a DOM element of
this type (and the other attributes are applied to this element).
  class⁠?: string
A CSS class name or a space-separated set of class names to be
added to the classes that the node already had.
  style⁠?: string
A string of CSS to be added to the node's existing style property.
  [string]: string | undefined
Any other properties are treated as regular DOM attributes.
    class
    DecorationSet implements DecorationSource
A collection of decorations, organized in such
a way that the drawing algorithm can efficiently use and compare
them. This is a persistent data structure—it is not modified,
updates create a new value.
  find(start⁠?: number, 
end⁠?: number, 
predicate⁠?: fn(spec: any) → boolean
) → Decoration[]
Find all decorations in this set which touch the given range
(including decorations that start or end directly at the
boundaries) and match the given predicate on their spec. When
start and end are omitted, all decorations in the set are
considered. When predicate isn't given, all decorations are
assumed to match.
  map(mapping: Mapping, doc: Node, options⁠?: Object) → DecorationSet
Map the set of decorations in response to a change in the
document.
  options
  onRemove⁠?: fn(decorationSpec: any)
When given, this function will be called for each decoration
that gets dropped as a result of the mapping, passing the
spec of that decoration.
  add(doc: Node, decorations: Decoration[]) → DecorationSet
Add the given array of decorations to the ones in the set,
producing a new set. Consumes the decorations array. Needs
access to the current document to create the appropriate tree
structure.
  remove(decorations: Decoration[]) → DecorationSet
Create a new set that contains the decorations in this set, minus
the ones in the given array.
  static create(doc: Node, decorations: Decoration[]) → DecorationSet
Create a set of decorations, using the structure of the given
document. This will consume (modify) the decorations array, so
you must make a copy if you want need to preserve that.
  static empty: DecorationSet
The empty set of decorations.
```

## Position Mapping (prosemirror-transform)

```
Position Mapping
Mapping positions from one document to another by running through the
step maps produced by steps is an important
operation in ProseMirror. It is used, for example, for updating the
selection when the document changes.
    interface
    Mappable
There are several things that positions can be mapped through.
Such objects conform to this interface.
  map(pos: number, assoc⁠?: number) → number
Map a position through this object. When given, assoc (should
be -1 or 1, defaults to 1) determines with which side the
position is associated, which determines in which direction to
move when a chunk of content is inserted at the mapped position.
  mapResult(pos: number, assoc⁠?: number) → MapResult
Map a position, and return an object containing additional
information about the mapping. The result's deleted field tells
you whether the position was deleted (completely enclosed in a
replaced range) during the mapping. When content on only one side
is deleted, the position itself is only considered deleted when
assoc points in the direction of the deleted content.
    class
    MapResult
An object representing a mapped position with extra
information.
  pos: number
The mapped version of the position.
  deleted: boolean
Tells you whether the position was deleted, that is, whether the
step removed the token on the side queried (via the assoc)
argument from the document.
  deletedBefore: boolean
Tells you whether the token before the mapped position was deleted.
  deletedAfter: boolean
True when the token after the mapped position was deleted.
  deletedAcross: boolean
Tells whether any of the steps mapped through deletes across the
position (including both the token before and after the
position).
```
