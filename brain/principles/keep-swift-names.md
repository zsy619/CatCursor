# Keep the Swift names

- The crate allows `non_snake_case` crate-wide, so every struct field,
  function, method and enum variant keeps its Swift name.
- Stored properties became public fields; computed properties became
  same-named methods; free functions became `pub fn`.
- The point is diffability: the Swift tree and the Rust tree could be
  compared line by line while the port was in flight.
- When a Swift name and a Rust idiom disagree, the Swift name wins.
  Rust-only additions (`store_folder`, `ordered_extras`) are the exception
  and are named for what they do.

→ [[codebase/rust-port]]
