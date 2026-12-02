# Author Notes

**December 6, 2026 · Shared authoritative execution**

The existing attack has been extracted into read-only src/world/attack.rs without changing its mechanics. The crate root now defines ActorId for the policy and world modules. The sole attack entry point changes intentionally from player_attack to submit.
