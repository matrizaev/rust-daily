use rust_daily_lesson::*;
#[test]
fn contract() {
    assert_eq!(Vec2::ZERO, Vec2::new(0.0, 0.0));
}

#[test]
fn arithmetic_updates_each_coordinate_independently() {
    const START: Vec2 = Vec2::new(2.0, -3.0);
    let step = Vec2::new(-5.0, 4.0);
    let sum = START + step;
    assert_eq!((sum.x, sum.y), (-3.0, 1.0));
    assert_eq!(START - step, Vec2::new(7.0, -7.0));
    assert_eq!(step * -2.0, Vec2::new(10.0, -8.0));
    let mut position = START;
    position += step;
    assert_eq!(position, Vec2::new(-3.0, 1.0));
    position *= 0.5;
    assert_eq!(position, Vec2::new(-1.5, 0.5));
}
