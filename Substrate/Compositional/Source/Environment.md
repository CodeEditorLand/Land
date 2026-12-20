```rust
// # Surface::Environment: the derived Environment table
//
// ## Contract
//
// - `ALL` as `&[(&str, &str)]`, `Get(<Key>) -> Option<&'static str>`,
//   `Resolve(<Key>) -> Option<String>` and `Tiers()` are derived from the
//   resolved `.env.Land*` environment.
// - `Resolve` reads the process environment first, then the generated table,
//   and expands `${Key}` / `$Key` references depth-guarded at 16.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from the
//   resolved `.env.Land*` files (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an unknown reference stays
//   unexpanded instead of looping.
// - Emits only discovered keys and the named `Tier*`, `Product*` and
//   `Network*` rows.
//
```
