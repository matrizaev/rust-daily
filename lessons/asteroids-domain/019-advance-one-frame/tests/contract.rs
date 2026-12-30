use rust_daily_lesson::*;
#[test]
fn contract() {
    use std::time::Duration;
    let mut rng = ScriptedRandom::new(vec![0.0]);
    let mut g = domain::PlayingGame::new(Screen::new(800., 600.), &mut rng);
    g.update(
        &Input {
            turn: Some(Turn::Right),
            thrust: true,
            fire: false,
        },
        Duration::from_millis(250),
        &mut rng,
    );
    g.update(
        &Input {
            fire: true,
            ..Input::default()
        },
        Duration::ZERO,
        &mut rng,
    );
    let p = g.bullets()[0].position();
    let angle = 0.875_f32;
    assert!((p.x - 400. - 33.75 * angle.sin()).abs() < 0.001);
    assert!((p.y - 300. + 33.75 * angle.cos()).abs() < 0.001);
}
