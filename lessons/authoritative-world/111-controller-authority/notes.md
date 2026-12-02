# Author Notes

**December 2, 2026 · Controller assignment authority**

Lead with a concrete controller-to-actor assignment and explain why the caller chooses only the target. The task follows the order learners can work in: admission and storage, health queries, then command routing. This is the first time the domain needs Dead; world/life.rs supplies the enum and transition. The starter attack expects fields added by the exercise. Tests distinguish living positive health, exact lethal and overkill death, and rejection without mutation.

Prepare two vacant entries before either write. Tests distinguish an occupied actor slot from an occupied controller slot and verify that neither rejection claims the other slot.
