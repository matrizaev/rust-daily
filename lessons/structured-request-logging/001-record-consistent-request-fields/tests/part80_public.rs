use std::sync::{Arc, Mutex};

use rust_daily_lesson::log_request_started;
use tracing::{
    Event, Subscriber,
    field::{Field, Visit},
};
use tracing_subscriber::{
    Registry,
    layer::{Context, Layer},
    prelude::*,
};

#[derive(Debug, Default, PartialEq, Eq)]
struct CapturedFields {
    event_name: Option<String>,
    request_id: Option<String>,
    user_id: Option<String>,
    attempt: Option<String>,
}

#[derive(Default)]
struct FieldVisitor {
    captured: CapturedFields,
}

impl FieldVisitor {
    fn record(&mut self, name: &str, value: String) {
        match name {
            "event_name" => self.captured.event_name = Some(value),
            "request_id" => self.captured.request_id = Some(value),
            "user_id" => self.captured.user_id = Some(value),
            "attempt" => self.captured.attempt = Some(value),
            _ => {}
        }
    }
}

impl Visit for FieldVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.record(field.name(), value.to_owned());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.record(
            field.name(),
            format!("{value:?}").trim_matches('"').to_owned(),
        );
    }
}

#[derive(Clone)]
struct CaptureLayer {
    captured: Arc<Mutex<Vec<CapturedFields>>>,
}

impl<S> Layer<S> for CaptureLayer
where
    S: Subscriber,
{
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let mut visitor = FieldVisitor::default();
        event.record(&mut visitor);
        self.captured.lock().unwrap().push(visitor.captured);
    }
}

#[test]
fn request_fields_support_known_and_anonymous_users() {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let subscriber = Registry::default().with(CaptureLayer {
        captured: captured.clone(),
    });
    tracing::subscriber::with_default(subscriber, || {
        log_request_started("req-1", Some("user-7"), 1);
        log_request_started("req-2", None, 2);
    });
    let events = captured.lock().unwrap();
    assert_eq!(events.len(), 2);
    for (event, (request, user, attempt)) in events
        .iter()
        .zip([("req-1", "user-7", "1"), ("req-2", "anonymous", "2")])
    {
        assert_eq!(event.event_name.as_deref(), Some("request.started"));
        assert_eq!(event.request_id.as_deref(), Some(request));
        assert_eq!(event.user_id.as_deref(), Some(user));
        assert_eq!(event.attempt.as_deref(), Some(attempt));
    }
}
