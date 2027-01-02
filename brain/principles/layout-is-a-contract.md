# Layout is a contract

- The primitive buffer is copied straight into the shader's memory. A field
  added on one side and forgotten on the other does not fail to compile:
  the shader reads the wrong offsets and the character comes out stretched.
- `layoutcheck` compares the Rust `Prim`/`Uniforms` structs against the
  Metal `struct Prim`/`struct U` by parsing both out of the source text, so
  a field of the wrong type is caught as well as a missing one.
- Two lines in the shader source must stay byte-identical:
  ```
  struct Prim { float4 a, b, sh, up, info, bb; };
  struct U { float4 view, headC, headF, headL, headU, fur, fur2, eye, pupil, outline, line, inner, acc, p1, p2, p3, p4, bbox, viewport; };
  ```

→ [[codebase/regression-suite]], [[codebase/objc2-gotchas]]
