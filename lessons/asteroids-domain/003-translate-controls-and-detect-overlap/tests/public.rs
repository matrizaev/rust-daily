use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    assert!(Input::default().turn.is_none());
    assert_eq!(Turn::Left.direction(), -1.0);
    assert_eq!(Turn::Right.direction(), 1.0);
    assert!(!circle_collide(Vec2::ZERO, 1.0, Vec2::new(3.0, 0.0), 2.0));
    assert!(circle_collide(Vec2::ZERO, 1.0, Vec2::new(2.0, 0.0), 2.0));
}

#[test]
fn controls_and_collision_use_both_axes() {
    let Input { turn, thrust, fire } = Input::default();
    assert!(turn.is_none() && !thrust && !fire);
    assert!(!circle_collide(
        Vec2::new(1., 1.),
        2.,
        Vec2::new(4., 5.),
        3.
    ));
    assert!(circle_collide(
        Vec2::new(1., 1.),
        2.,
        Vec2::new(4., 5.),
        3.1
    ));
}
