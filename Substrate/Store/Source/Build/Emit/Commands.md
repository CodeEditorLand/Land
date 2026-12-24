```rust
// # Surface::Commands: the derived Commands table
//
// ## Contract
//
// - `DIGEST`, `COUNT`, `ALL` as `&[(&str, &str)]`, `Known(<Id>) -> bool` and
//   the `Id::*` constants are derived from `Store::Command` rows.
// - `Known` is `true` when any row's first field equals `<Id>`; otherwise
//   `false`.
// - Constant names MUST stay unique case-insensitively; a later colliding id
//   receives a numeric suffix.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an absent store emits an empty
//   `ALL` list.
// - `Known` is a linear scan over `ALL` and ignores the second field; no
//   ordering is guaranteed.
//
```
