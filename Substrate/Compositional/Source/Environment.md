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

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
```
