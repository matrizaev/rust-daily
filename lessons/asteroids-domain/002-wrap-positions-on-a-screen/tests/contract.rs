use rust_daily_lesson::*;
#[test]
fn contract() {
    let screen = Screen::new(100.0, 60.0);
    for (x, y, a, b) in [
        (304.0, -121.0, 4.0, 59.0),
        (-207.0, 185.0, 93.0, 5.0),
        (100.0, -1.0, 100.0, 59.0),
        (0.0, 60.0, 0.0, 60.0),
    ] {
        assert_eq!(screen.wrap(Vec2::new(x, y)), Vec2::new(a, b));
    }
}

#[test]
fn both_coordinates_must_be_within_the_inclusive_edges() {
    const SCREEN: Screen = Screen::new(100.0, 60.0);
    for (x, y) in [(0.0, 0.0), (0.0, 60.0), (100.0, 0.0), (40.0, 20.0)] {
        assert!(SCREEN.contains(Vec2::new(x, y)));
    }
    for (x, y) in [(-1.0, 40.0), (101.0, 30.0), (20.0, -1.0), (10.0, 61.0)] {
        assert!(!SCREEN.contains(Vec2::new(x, y)));
    }
}
