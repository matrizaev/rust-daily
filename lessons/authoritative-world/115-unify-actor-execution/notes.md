# Author Notes

**December 6, 2026 · Shared authoritative execution**

ActorSetup now specifies ControlMode for the lifetime. The assignment owns the mode and optional target, while the supplied single-controller pass uses detached policy. Lesson 127 replaces the single-controller entry point with an ordered pass. Tests verify that the rejected external bot command never touches the target.

`submit` replaces `submit_attack` here; `submit_move` stays public through lesson 117. The compile-fail fixture uses the real `execute_intent` method and checks that an external caller cannot bypass controller authorization by supplying an actor ID.
