# Author Notes

**December 6, 2026 · Shared authoritative execution**

Manual input and policy proposals use exactly the same `submit` operation. The trusted host owns the binding between a caller and its `ControllerId`; the simulation does not authenticate callers or classify controllers. Observation moves into `world/observation.rs` so only the world can borrow raw actor state.

`submit` replaces `submit_attack` here; `submit_move` stays public through lesson 117. The compile-fail fixtures exercise real private details: the intent dispatcher and the actor registry.

The supplied `Intent` moves from `world.rs` to `world/control.rs` and remains available through the world public API. Policy imports that vocabulary; submission has no dependency on policy.
