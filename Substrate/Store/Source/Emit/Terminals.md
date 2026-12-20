```rust
// # Surface::Terminals: the derived Terminals registry
//
// ## Contract
//
// - `TERMINALS` as `&[(&str, &str, &str, &str, &str, &[&str], &str)]` and
//   `Terminal(<Id>) -> Option<&'static ...>` are derived from
//   `Store::Terminal` rows.
// - `Terminal` returns the first row whose first field equals `<Id>`; `None`
//   otherwise.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an absent store emits an empty
//   `TERMINALS` list.
// - `Terminal` is a linear scan over `TERMINALS` and ignores every field after
//   the first; no ordering is guaranteed.
//
```
