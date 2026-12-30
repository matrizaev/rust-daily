use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use std::time::Duration;
    let screen=Screen::new(2000.0,2000.0);
    let mut ship=domain::Ship::spawn(screen);
    ship.accelerate(Duration::from_secs(2));
    ship.update(Duration::from_secs(1),screen);
    assert_eq!(ship.position(),Vec2::new(1000.0,620.0));
    ship.rotate(Turn::Right,Duration::from_secs(1));
    assert_eq!(ship.heading(),3.5);
}

#[test]
fn ship_wraps_after_a_partial_second_of_motion() {
    use std::time::Duration;
    let screen = Screen::new(100.0, 100.0);
    let mut ship = domain::Ship::spawn(screen);
    let dt = Duration::from_millis(500);
    ship.accelerate(dt);
    ship.update(dt, screen);
    assert_eq!(ship.position(), Vec2::new(50.0, 95.0));
}
