# Features are declared as data

- A species declares its features (horns, mane, whiskers, ridges, scales).
  The `features` check reads the declaration and the rig and fails if a
  declared feature is not actually drawn.
- The species catalogue is rows of data, not branches in the drawing code.
  Adding a species should mean adding a row.
- The gallery filter, the status menu and the frame counts all read the
  same declaration, so they cannot disagree.

→ [[codebase/species-and-styles]]
