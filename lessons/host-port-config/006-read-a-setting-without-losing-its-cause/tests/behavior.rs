use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let err = read_setting(std::path::Path::new("absent/config")).unwrap_err();
    assert_eq!(err.kind(), "file_read");
    assert!(std::error::Error::source(&err)
        .unwrap()
        .is::<std::io::Error>());
}

#[test]
fn returns_the_full_setting_without_trimming() {
    let path = std::env::temp_dir().join(format!("config-{}.txt", std::process::id()));
    std::fs::write(&path, " 8080\n").unwrap();
    let value = read_setting(&path);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(value.unwrap(), " 8080\n");
}
