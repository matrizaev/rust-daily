use rust_daily_lesson::*;
#[test]
fn contract() {
    let screen = Screen::new(800., 600.);
    let mut ship = domain::Ship::spawn(screen);
    assert_eq!(ship.heading(), 0.);
    let dt = std::time::Duration::from_secs_f32(0.25);
    ship.rotate(Turn::Right, dt);
    ship.accelerate(dt);
    ship.update(dt, screen);
    assert!(ship.position().x > 400. && ship.position().y < 300.);
}
