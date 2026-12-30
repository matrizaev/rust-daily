use rust_daily_lesson::*;
#[test]
fn contract() {
    use domain::*;
    use std::time::Duration;
    let s = Screen::new(800., 600.);
    let ship = Ship::spawn(s);
    let dt = Duration::from_secs(1);
    let config = WeaponConfig::new(dt, 20., 40., dt * 2);
    let mut bullet = config.bullet(FiringPose::from(&ship));
    assert_eq!(bullet.position(), Vec2::new(400., 280.));
    assert!(bullet.update(dt, s));
    assert_eq!(bullet.position(), Vec2::new(400., 240.));
    assert!(!bullet.update(dt, s));
}

#[test]
fn rotated_pose_uses_the_captured_heading() {
    use domain::*;
    use std::time::Duration;
    let screen = Screen::new(800., 600.);
    let mut ship = Ship::spawn(screen);
    let dt = Duration::from_millis(250);
    ship.rotate(Turn::Right, dt);
    let pose = FiringPose::from(&ship);
    ship.rotate(Turn::Left, dt);
    let config = WeaponConfig::new(dt, 10., 80., dt * 2);
    let mut bullet = config.bullet(pose);
    assert!(bullet.update(dt, screen));
    let angle = 0.875_f32;
    let expected = screen.center() + Vec2::new(angle.sin(), -angle.cos()) * 30.;
    assert!((bullet.position() - expected).length() < 0.001);
}
