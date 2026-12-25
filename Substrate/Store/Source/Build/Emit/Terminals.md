```rust
// # Surface::Terminals: the derived Terminals registry
//
// ## Contract
//
// - `TERMINALS` as `&[(&str, &str, &str, &str, &str, &[&str], &str)]` and
//   `Terminal(<ID>) -> Option<&'static ...>` are derived from
//   `Store::Terminal` rows.
// - `Terminal` returns the first row whose first field equals `<ID>`; `None`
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
