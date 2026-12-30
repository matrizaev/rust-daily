use rust_daily_lesson::{first_valid_config, Config};
#[test]
fn borrows_the_first_equal_candidate_after_an_invalid_one() {
    let candidates = [
        Config {
            max_connections: 0,
            ..Config::default()
        },
        Config::default(),
        Config::default(),
    ];
    assert!(std::ptr::eq(
        first_valid_config(&candidates).unwrap(),
        &candidates[1]
    ));
    assert!(std::ptr::eq(
        first_valid_config(&candidates[1..]).unwrap(),
        &candidates[1]
    ));
    assert!(first_valid_config(&[]).is_none());
}
