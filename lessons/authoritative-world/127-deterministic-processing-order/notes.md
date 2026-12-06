# Author Notes

**December 18, 2026 · Deterministic processing order**

The application owns the ordered roster. An idle controller has no roster entry; the simulation's assignment map remains unordered. The pass uses the existing world-owned `Intent` vocabulary and distinguishes observation rejection, no proposal, and the result of submitting a proposal. Tests vary admission and roster insertion order independently; a focused source check keeps the editable pass on `observe` and `submit`.
