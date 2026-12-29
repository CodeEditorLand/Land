```rust
// # Surface::@Table@: the derived @Table@ table
//
// ## Contract
//
// - `Table!` expands the store into `TABLE` (`"@Table@"`), `DIGEST`,
//   `COUNT`, `ALL` as `&[@Tuple@]`, `Walk` and @LookupRule@.
// - @LookupBullet@
// - `MUST NOT` be edited by hand: `Build/Surface` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build/Surface` run; an absent store emits
//   an empty `ALL` list.
// - @LookupLimit@
//
// Cohesive mechanism: the table constants and lookup are one generated
// store and walker; splitting would break the `Table!` expansion.
// Store: the packed columns and `Build_All` below. Walker: Table! expands `Rows` into TABLE, DIGEST, COUNT, ALL, Walk and the lookup.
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
