# Author Notes

**December 7, 2026 · Narrow rule fact inputs**

Reach and armor are supplied at this transition; self-target and liveness checks already exist from Day 2. The check takes World in the starter to make the dependency visible. The solution gathers the same facts from the pair already needed for mutation.

`LivingTarget` is a temporary copy of facts from the `Alive` variant, not another authoritative state. Once eligibility returns it, the transition needs neither another registry lookup nor another liveness check.
