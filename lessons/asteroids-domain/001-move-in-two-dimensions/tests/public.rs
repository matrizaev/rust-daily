use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut p=Vec2::new(3.0,4.0);
    assert_eq!(p.length(),5.0);
    p *= 2.0;
    p += Vec2::new(1.0,0.0);
    assert_eq!(p-Vec2::new(1.0,0.0),Vec2::new(3.0,4.0)*2.0);
}
