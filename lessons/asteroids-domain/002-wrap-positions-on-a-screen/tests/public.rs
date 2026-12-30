use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let s=Screen::new(100.0,60.0);
    assert_eq!(s.center(),Vec2::new(50.0,30.0));
    assert_eq!(s.wrap(Vec2::new(-1.0,61.0)),Vec2::new(99.0,1.0));
    assert!(s.contains(Vec2::new(s.width(),s.height())));
    assert_eq!(s.wrap(Vec2::new(100.0,60.0)),Vec2::new(100.0,60.0));
}
