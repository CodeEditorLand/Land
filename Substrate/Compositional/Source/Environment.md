```rust
// # Surface::Environment: the derived Environment snapshot data table
//
// ## Contract
//
// - `ALL` as `&[(&str, &str)]` is derived from the resolved `.env.Land*`
//   environment and emitted into `OUT_DIR/EnvironmentSnapshot.rs`.
// - `Get`, `Resolve`, `Expand` and `Tiers` are owned by
//   `Hosted::Environment::Baked::Snapshot`, which the consuming crate binds to
//   `ALL`; `Resolve` reads the process environment first, then the baked table,
//   and expands `${Key}` / `$Key` references depth-guarded at 16.
// - `MUST NOT` be edited by hand: `Build` regenerates the table from the
//   resolved `.env.Land*` files (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build` run; an unknown reference stays
//   unexpanded instead of looping.
// - Emits only discovered keys and the named `Tier*`, `Product*` and
//   `Network*` rows.
//


---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker