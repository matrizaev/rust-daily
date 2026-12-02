# Author Notes

**December 23, 2026 · Relevant work revisions**

The revision increments at request creation rather than queue acceptance: selecting a replacement destination supersedes old work immediately. Authority and result application are still confined to World.

Review the stamp fields and `finish`, then the two World methods. `Actor::bump_route_revision`, `Actor::relocate`, and the overflow regression are supplied in `world.rs`. Request creation and result application each report exhaustion at their own boundary. Keep `origin` as path geometry, not as a freshness token.
