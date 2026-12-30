use rust_daily_lesson::*;
#[test]
fn contract() {
    use domain::*;
    let g = PlayingGame::new(Screen::new(800., 600.));
    assert!(g.asteroids().is_empty() && g.bullets().is_empty());
    assert_eq!(g.lives().value(), 3);
    assert_eq!(g.score(), Score::ZERO);
    assert_eq!(g.wave(), Wave::FIRST);
    let _: &[Asteroid] = g.asteroids();
    let _: &[Bullet] = g.bullets();
    assert_ne!(PlayOutcome::Continued, PlayOutcome::PlayerKilled(g.score()));
}
