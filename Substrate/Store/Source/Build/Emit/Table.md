```rust
//! # Surface::@Table@: the derived @Table@ table
//!
//! ## Contract
//!
//! - `Table!` expands the store into `TABLE` (`"@Table@"`), `DIGEST`,
//!   `COUNT`, `ALL` as `&[@Tuple@]`, `Walk` and @LookupRule@.
//! - @LookupBullet@
//! - `MUST NOT` be edited by hand: `Build/Surface` regenerates the file from
//!   `Knowledge.redb` (mechanism: generated output).
//!
//! ## Limits
//!
//! - Only as current as the last `Build/Surface` run; an absent store emits
//!   an empty `ALL` list.
//! - @LookupLimit@
//!
//! Cohesive mechanism: the table constants and lookup are one generated
//! store and walker; splitting would break the `Table!` expansion.
//! Store: the packed columns and `Build_All` below. Walker: Table! expands `Rows` into TABLE, DIGEST, COUNT, ALL, Walk and the lookup.
```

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
