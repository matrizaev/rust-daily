use rust_daily_lesson::*;
#[test]
fn contract() {
    use domain::*;
    use std::time::Duration;
    let s = Screen::new(800., 600.);
    let mut p = Player::new(NonZeroLives::new(2).unwrap(), s);
    let dt = Duration::from_millis(250);
    p.rotate(Turn::Right, dt);
    p.accelerate(dt);
    p.update(dt, s);
    assert!(p.ship().ship().unwrap().position().x > 400.);
    assert!(p.fire().is_some());
    p.update(dt, s);
    assert!(p.fire().is_some());
}

#[test]
fn weapon_config_controls_the_shot_and_the_next_trigger_pull() {
    use domain::*;
    use std::time::Duration;
    let screen = Screen::new(2000., 2000.);
    let mut player = Player::new(NonZeroLives::new(2).unwrap(), screen);
    let mut shot = player.fire().unwrap();
    assert_eq!(shot.position(), Vec2::new(1000., 980.));
    assert!(shot.update(Duration::from_millis(500), screen));
    assert_eq!(shot.position(), Vec2::new(1000., 720.));
    assert!(shot.update(Duration::from_millis(599), screen));
    assert!(!shot.update(Duration::from_millis(1), screen));

    player.update(Duration::from_millis(249), screen);
    assert!(player.fire().is_none());
    player.update(Duration::from_millis(1), screen);
    assert!(player.fire().is_some());

    player.update(ShipState::INVULNERABILITY_TIME, screen);
    assert!(!player.hit());
    assert!(player.fire().is_none());
}
