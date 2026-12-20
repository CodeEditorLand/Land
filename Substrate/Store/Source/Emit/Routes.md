```rust
// # Surface::Routes: the derived Routes table
//
// ## Contract
//
// - `ROUTE_DIGEST` and the route tables (`ROUTES` or `ROUTES_BASE` plus one
//   per-capability table and `Routes()`) are derived from `Store::Route` rows
//   and active rails.
// - `MUST NOT` be edited by hand: `Build` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an absent store emits empty route
//   tables.
// - A route naming an unknown or uncompiled capability fails the build.
//
```
