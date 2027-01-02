# One design system

- The control centre follows Telegram Desktop's own light and dark design.
  The two are the same design with the canvas turned dark.
- Every interface colour comes from the palette. The `uicolors` check fails
  a hard-coded colour literal in the interface code.
- The palette is derived from a few accent colours in HSV, so one accent
  choice recolours the whole interface.
- `NSColor` is not `Send`/`Sync`, so the palette stores plain RGB triples
  and converts to `NSColor` at the point of drawing.

→ `crate::palette`, `crate::theme`
