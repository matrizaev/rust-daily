use rust_daily_lesson::{ActorId, AppliedAttack, PostHitState};

fn main() {
    let _forged = AppliedAttack {
        source: ActorId(1),
        target: ActorId(2),
        damage: 10.try_into().unwrap(),
        target_state: PostHitState::Defeated,
    };
}
