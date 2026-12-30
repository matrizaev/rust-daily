use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut rng=ScriptedRandom::new(vec![0.0]);
    let game=domain::PlayingGame::new(Screen::new(800.0,600.0),&mut rng);
    assert_eq!(game.asteroids().len(),4);
    assert_eq!(game.asteroids()[0].position(),Vec2::ZERO);
    assert!(game.bullets().is_empty());
    assert_eq!(game.score().value(),0);
    assert_eq!(game.wave().value(),1);
}
