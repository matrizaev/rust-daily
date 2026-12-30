use rust_daily_lesson::{
    domain::{PlayOutcome, PlayingGame},
    Input, Screen, ScriptedRandom,
};
use std::time::Duration;
#[test]
fn advances_projectiles_and_rocks_without_resolving_collisions() {
    let mut rng = ScriptedRandom::new(vec![0.0]);
    let mut game = PlayingGame::new(Screen::new(800.0, 600.0), &mut rng);
    let fire = Input {
        fire: true,
        ..Input::default()
    };
    assert_eq!(
        game.update(&fire, Duration::ZERO, &mut rng),
        PlayOutcome::Continued
    );
    assert_eq!(game.bullets().len(), 1);
    assert_eq!(
        game.update(&Input::default(), Duration::from_secs(2), &mut rng),
        PlayOutcome::Continued
    );
    assert!(game.bullets().is_empty());
    assert_eq!(game.asteroids()[0].position().x, 80.0);
}
