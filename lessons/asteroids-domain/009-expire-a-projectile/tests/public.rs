use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use std::time::Duration;
    let s=Screen::new(10.0,10.0);
    let dt = Duration::from_millis(500);
    let mut b=domain::Bullet::new(Vec2::ZERO,Vec2::new(1.0,0.0),dt*2);
    assert!(b.update(dt,s));
    assert_eq!(b.position(), Vec2::new(0.5, 0.0));
    assert!(!b.update(dt,s));
    let mut edge=domain::Bullet::new(Vec2::ZERO,Vec2::new(-1.0,0.0),dt*2);
    assert!(!edge.update(dt,s));
}
