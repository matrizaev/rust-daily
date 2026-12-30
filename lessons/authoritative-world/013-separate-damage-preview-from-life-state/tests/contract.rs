use rust_daily_lesson::*;
#[test]
fn contract() {
    assert_eq!(damage_amount(3, 5), 0);
    assert_eq!(damage_amount(9, 4), 5);
    let hp = 7.try_into().unwrap();
    assert_eq!(
        ActorLife::Alive(hp).post_hit_state(),
        PostHitState::Survived(hp)
    );
    assert_eq!(ActorLife::Dead.post_hit_state(), PostHitState::Defeated);
}
#[test]
fn report_fields_are_typed() {
    fn check(hit: AppliedAttack) {
        let _: ActorId = hit.source();
        let _: ActorId = hit.target();
        let _: std::num::NonZeroU16 = hit.damage();
        let _: PostHitState = hit.target_state();
    }
    let _: fn(AppliedAttack) = check;
}
