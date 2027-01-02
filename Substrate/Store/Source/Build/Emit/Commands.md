```rust
//! # Surface::Commands: the derived Commands table
//!
//! ## Contract
//!
//! - `DIGEST`, `COUNT`, `ALL` as `&[(&'static str, &'static str)]`, `Known(<ID>) -> bool` and
//!   the `ID::*` constants are derived from `Store::Command` rows.
//! - `Known` is `true` when any row's first field equals `<ID>`; otherwise
//!   `false`.
//! - Constant names MUST stay unique case-insensitively; a later colliding id
//!   receives a numeric suffix.
//! - `MUST NOT` be edited by hand: `Build` regenerates the file from
//!   `Knowledge.redb` (mechanism: generated output).
//!
//! ## Limits
//!
//! - Only as current as the last `Build` run; an absent store emits an empty
//!   `ALL` list.
//! - `Known` is a linear scan over `ALL` and ignores the second field; no
//!   ordering is guaranteed.
//!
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
