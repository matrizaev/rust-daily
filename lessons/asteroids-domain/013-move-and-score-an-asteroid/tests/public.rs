use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use domain::*;
    for (kind, radius, score) in [
        (AsteroidKind::Large, 40.0, 20),
        (AsteroidKind::Medium, 22.0, 50),
        (AsteroidKind::Small, 12.0, 100),
    ] {
        let mut a = Asteroid::new(kind, Vec2::ZERO, Vec2::new(1.0, 0.0));
        assert_eq!((a.radius(), a.score().value()), (radius, score));
        a.update(std::time::Duration::from_secs(1), Screen::new(10.0, 10.0));
        assert_eq!(a.position(), a.velocity());
    }
}

#[test]
fn motion_preserves_kind_and_velocity_while_wrapping() {
    use domain::*;
    let velocity = Vec2::new(12., -8.);
    let mut a = Asteroid::new(AsteroidKind::Medium, Vec2::new(8., 1.), velocity);
    a.update(std::time::Duration::from_millis(500), Screen::new(10., 10.));
    assert_eq!(a.position(), Vec2::new(4., 7.));
    assert_eq!(a.velocity(), velocity);
    assert_eq!(a.kind(), AsteroidKind::Medium);
}
