use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let a = Position {
        x: i16::MIN,
        y: i16::MIN,
    };
    let b = Position {
        x: i16::MAX,
        y: i16::MAX,
    };
    assert_eq!(a.manhattan_distance(b), 131070);
    let _ = Intent::Attack { target: ActorId(2) };
}

#[test]
fn distance_counts_both_axes_in_either_direction() {
    let start = Position { x: -3, y: 8 };
    let end = Position { x: 4, y: -2 };
    assert_eq!(start.manhattan_distance(start), 0);
    assert_eq!(start.manhattan_distance(end), 17);
    assert_eq!(end.manhattan_distance(start), 17);
    assert_eq!(start.manhattan_distance(Position { x: -3, y: 5 }), 3);
    assert_eq!(start.manhattan_distance(Position { x: -1, y: 8 }), 2);
}
