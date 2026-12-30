use rust_daily_lesson::{
    application::{NewUser, RepositoryError, UserId, UserRepository},
    infrastructure::InMemoryUserRepository,
    log_authentication_attempt, trace_registration, RegisterUserDto, Secret,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use tracing::{
    field::{Field, Visit},
    span::{Attributes, Id},
    Event, Span,
};
use tracing_subscriber::{
    layer::{Context, Layer},
    prelude::*,
    Registry,
};

#[derive(Default, Debug)]
struct Fields(BTreeMap<String, String>);
impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.record_str(field, &format!("{value:?}"));
    }
}

#[derive(Default, Debug)]
struct Trace {
    spans: Vec<Fields>,
    events: Vec<Fields>,
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Trace>>);
impl Layer<Registry> for Capture {
    fn on_new_span(&self, attrs: &Attributes<'_>, _: &Id, _: Context<'_, Registry>) {
        if attrs.metadata().name() == "http.request" {
            let mut fields = Fields::default();
            attrs.record(&mut fields);
            self.0.lock().unwrap().spans.push(fields);
        }
    }
    fn on_event(&self, event: &Event<'_>, _: Context<'_, Registry>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        self.0.lock().unwrap().events.push(fields);
    }
}

struct Slow;
impl UserRepository for Slow {
    async fn email_exists(&self, _: &str) -> Result<bool, RepositoryError> {
        assert_eq!(Span::current().metadata().unwrap().name(), "http.request");
        std::future::pending().await
    }
    async fn save(&self, _: NewUser) -> Result<UserId, RepositoryError> {
        panic!("timed out before saving")
    }
}

#[actix_rt::test]
async fn events_do_not_leak_credentials_or_duplicate_outcomes() {
    let capture = Capture::default();
    let subscriber = Registry::default().with(capture.clone());
    let _guard = tracing::subscriber::set_default(subscriber);
    log_authentication_attempt("req-77", Secret::new("canary-credential"));
    let auth = std::mem::take(&mut *capture.0.lock().unwrap());
    let recorded = format!("{auth:?}");
    assert!(recorded.contains("req-77") && recorded.contains("[redacted]"));
    assert!(!recorded.contains("canary-credential"));

    let repo = InMemoryUserRepository::new();
    for (status, kind) in [
        (400, Some("validation")),
        (201, None),
        (409, Some("repository")),
        (504, Some("timeout")),
    ] {
        let request_id = format!("request-{status}");
        let input = RegisterUserDto {
            email: (status != 400).then(|| "a@b".into()),
            display_name: Some("Ada".into()),
        };
        let response = if status == 504 {
            trace_registration(&request_id, &Slow, input).await
        } else {
            trace_registration(&request_id, &repo, input).await
        };
        assert_eq!(response.status, status);
        let trace = std::mem::take(&mut *capture.0.lock().unwrap());
        assert!(
            trace
                .spans
                .iter()
                .any(|s| s.0.get("request_id") == Some(&request_id)
                    && s.0.get("path").map(String::as_str) == Some("/register")),
            "{trace:?}"
        );
        let events = |name: &str| {
            trace
                .events
                .iter()
                .filter(|e| e.0.get("event_name").map(String::as_str) == Some(name))
                .collect::<Vec<_>>()
        };
        let attempts = events("register.attempt");
        assert_eq!(attempts.len(), 1, "{trace:?}");
        let fields = &attempts[0].0;
        assert_eq!(fields["request_id"], request_id);
        assert_eq!(fields["success"], (status == 201).to_string());
        assert_eq!(
            fields["user_id"],
            if status == 201 { "1" } else { "anonymous" }
        );
        if let Some(expected) = kind {
            assert!(
                events("request.failed")
                    .iter()
                    .any(|e| e.0.get("error.kind").map(String::as_str) == Some(expected)),
                "{trace:?}"
            );
        }
    }
}
