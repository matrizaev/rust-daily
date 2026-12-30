use rust_daily_lesson::*;
#[test]
fn contract() {
    let mut rng = ScriptedRandom::new(vec![0.1, 0.9, 0.5, 0., 0.5, 0.9, 0.1, 0.25, 0., 0.]);
    let game = domain::PlayingGame::new(Screen::new(800., 600.), &mut rng);
    let rocks = game.asteroids();
    assert_eq!(rocks[0].position(), Vec2::new(800., 300.));
    assert_eq!(rocks[1].position(), Vec2::new(200., 0.));
    assert_eq!(rocks[0].velocity(), Vec2::new(75., 0.));
}
