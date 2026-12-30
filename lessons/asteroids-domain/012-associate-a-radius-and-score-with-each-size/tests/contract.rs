use rust_daily_lesson::*;
#[test]
fn contract() {
    use domain::AsteroidKind::*;
    for (kind, r, p) in [(Large, 40., 20), (Medium, 22., 50), (Small, 12., 100)] {
        assert_eq!(kind.radius(), r);
        assert_eq!(kind.score().value(), p);
    }
}

#[test]
fn scores_are_typed_and_kinds_are_copyable_values() {
    use domain::{AsteroidKind, Score};
    fn require_traits<T: std::fmt::Debug + Copy + Eq>() {}
    require_traits::<AsteroidKind>();
    let _: fn(AsteroidKind) -> Score = AsteroidKind::score;
    let _: fn(AsteroidKind) -> f32 = AsteroidKind::radius;
}
