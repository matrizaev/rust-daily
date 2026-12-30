use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut r = ScriptedRandom::new(vec![0.25, 0.75]);
    assert_eq!(Random::range(&mut r, 10.0, 30.0), 15.0);
    assert!(!Random::chance(&mut r, 0.5));
    assert_eq!(r.range(0.0, 4.0), 1.0);
    assert_eq!(ScriptedRandom::new(vec![]).range(4.0, 6.0), 4.0);
}

#[test]
fn chance_preserves_the_probability_threshold() {
    let mut rng = ScriptedRandom::new(vec![0.5]);
    assert!(!rng.chance(0.5));
    assert!(rng.chance(0.5 + f64::EPSILON));
}
