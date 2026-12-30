// Exercise the internal stream without making it part of the public API.
include!("../src/lib.rs");

#[test]
fn each_draw_advances_the_same_stream() {
    let mut stream = rolls::RollStream::default();
    let expected = [AttackRoll::Normal, AttackRoll::Normal, AttackRoll::Critical];
    for roll in expected {
        assert_eq!(stream.next(), roll);
    }
}
