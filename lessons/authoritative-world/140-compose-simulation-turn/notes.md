# Author Notes

**December 31, 2026 · Deterministic turn composition**

No mechanics change in this snapshot. `run_turn` appears first, ahead of the supplied pass and input adapters, and uses only public world operations. The host lends its roster. The combat unit regressions remain under `#[cfg(test)]` in `world.rs`. Integration tests cover phase order, clock overflow, and equivalence with ordered public submissions across independently permuted admission and roster insertion orders.
