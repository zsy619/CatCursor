# Measured, not opined

- Every claim about how the pet looks is a regression check, not an opinion.
- A change that alters the drawing must move a check; if no check moved, the
  change was not verified.
- Checks read the rig and compare it with what the animal really is.
  They never compare screenshots against a golden image.
- A flaky check is a broken check. Fix the check; do not retry it.
  - The pointer-colour check slept 250 ms and failed at random. It now
    polls for the expected colour with a 1.5 s timeout.

→ [[codebase/regression-suite]]
