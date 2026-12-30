#[actix_rt::test]
async fn inspect_event() {
    use rust_daily_lesson::*;
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .without_time()
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let value = in_request_span("req-7", "/orders", async {
        tracing::info!("visited");
        42
    })
    .await;
    assert_eq!(value, 42);
    let log = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    for field in ["http.request", "req-7", "/orders", "visited"] {
        assert!(log.contains(field), "{log}");
    }
}
