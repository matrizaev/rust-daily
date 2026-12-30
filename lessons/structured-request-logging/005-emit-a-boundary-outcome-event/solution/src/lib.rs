#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress {
    value: String,
}

impl EmailAddress {
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailValidationError {
    Empty,
    MissingAt,
    MissingDomain,
}

impl TryFrom<&str> for EmailAddress {
    type Error = EmailValidationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(EmailValidationError::Empty);
        }

        let (_local, domain) = value
            .split_once('@')
            .ok_or(EmailValidationError::MissingAt)?;

        if domain.is_empty() {
            return Err(EmailValidationError::MissingDomain);
        }

        Ok(Self {
            value: value.to_owned(),
        })
    }
}

impl std::fmt::Display for EmailAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl std::fmt::Display for EmailValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "email address is empty"),
            Self::MissingAt => write!(f, "email address is missing @"),
            Self::MissingDomain => write!(f, "email address is missing a domain"),
        }
    }
}

impl std::error::Error for EmailValidationError {}

impl std::str::FromStr for EmailAddress {
    type Err = EmailValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value)
    }
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct RegisterUserDto {
    pub email: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterUserCommand {
    email: EmailAddress,
    display_name: String,
}

impl RegisterUserCommand {
    pub fn new(email: EmailAddress, display_name: impl Into<String>) -> Self {
        Self {
            email,
            display_name: display_name.into(),
        }
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterUserValidationError {
    MissingEmail,
    MissingDisplayName,
    EmptyEmail,
    InvalidEmail(EmailValidationError),
    EmptyDisplayName,
}

impl TryFrom<RegisterUserDto> for RegisterUserCommand {
    type Error = RegisterUserValidationError;

    fn try_from(value: RegisterUserDto) -> Result<Self, Self::Error> {
        let email = value
            .email
            .ok_or(RegisterUserValidationError::MissingEmail)?;
        let display_name = value
            .display_name
            .ok_or(RegisterUserValidationError::MissingDisplayName)?;
        let email = email.trim();
        let display_name = display_name.trim();

        if email.is_empty() {
            return Err(RegisterUserValidationError::EmptyEmail);
        }

        if display_name.is_empty() {
            return Err(RegisterUserValidationError::EmptyDisplayName);
        }

        Ok(Self {
            email: EmailAddress::try_from(email).map_err(RegisterUserValidationError::InvalidEmail)?,
            display_name: display_name.to_owned(),
        })
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct BulkRegisterDto {
    pub users: Vec<RegisterUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkRegisterCommand {
    commands: Vec<RegisterUserCommand>,
}

impl BulkRegisterCommand {
    pub fn commands(&self) -> &[RegisterUserCommand] {
        &self.commands
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulkRegisterError {
    EmptyBatch,
    InvalidUser {
        index: usize,
        error: RegisterUserValidationError,
    },
}

impl TryFrom<BulkRegisterDto> for BulkRegisterCommand {
    type Error = BulkRegisterError;

    fn try_from(value: BulkRegisterDto) -> Result<Self, Self::Error> {
        if value.users.is_empty() {
            return Err(BulkRegisterError::EmptyBatch);
        }

        let mut commands = Vec::with_capacity(value.users.len());
        for (index, dto) in value.users.into_iter().enumerate() {
            let command = RegisterUserCommand::try_from(dto)
                .map_err(|error| BulkRegisterError::InvalidUser { index, error })?;
            commands.push(command);
        }

        Ok(Self { commands })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRegistered {
    pub user_id: u64,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UserRegisteredDto {
    pub id: String,
    pub email: String,
}

impl From<UserRegistered> for UserRegisteredDto {
    fn from(value: UserRegistered) -> Self {
        Self {
            id: value.user_id.to_string(),
            email: value.email,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RegistrationFailure {
    #[error("invalid registration")]
    Invalid(#[from] RegisterUserValidationError),
    #[error("registration failed")]
    Service(#[from] application::RegisterUserError),
}

impl std::fmt::Display for RegisterUserValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingEmail => f.write_str("missing email"),
            Self::MissingDisplayName => f.write_str("missing display name"),
            Self::EmptyEmail => f.write_str("empty email"),
            Self::EmptyDisplayName => f.write_str("empty display name"),
            Self::InvalidEmail(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for RegisterUserValidationError {}

pub mod application {
    use std::time::Duration;

    use thiserror::Error;

    use crate::RegisterUserCommand;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct UserId(u64);

    impl UserId {
        pub fn new(value: u64) -> Self {
            Self(value)
        }

        pub fn value(self) -> u64 {
            self.0
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NewUser {
        email: String,
        display_name: String,
    }

    impl NewUser {
        pub fn from_command(command: RegisterUserCommand) -> Self {
            Self {
                email: command.email.value,
                display_name: command.display_name,
            }
        }

        pub fn email(&self) -> &str {
            &self.email
        }

        pub fn display_name(&self) -> &str {
            &self.display_name
        }
    }

    #[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum RepositoryError {
        #[error("repository is unavailable")]
        Unavailable,
        #[error("email already exists")]
        Conflict,
    }

    pub trait UserRepository: Send + Sync {
        fn email_exists(
            &self,
            email: &str,
        ) -> impl std::future::Future<Output = Result<bool, RepositoryError>> + Send;

        fn save(
            &self,
            user: NewUser,
        ) -> impl std::future::Future<Output = Result<UserId, RepositoryError>> + Send;
    }

    #[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
    pub enum RegisterUserError {
        #[error("email already exists")]
        DuplicateEmail,
        #[error("registration timed out")]
        TimedOut,
        #[error("repository failure")]
        Repository(#[from] RepositoryError),
    }

    pub async fn register_user<R: UserRepository>(
        repository: &R,
        command: RegisterUserCommand,
    ) -> Result<UserId, RegisterUserError> {
        if repository.email_exists(command.email().as_str()).await? {
            return Err(RegisterUserError::DuplicateEmail);
        }

        match repository.save(NewUser::from_command(command)).await {
            Ok(user_id) => Ok(user_id),
            Err(RepositoryError::Conflict) => Err(RegisterUserError::DuplicateEmail),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn register_user_with_timeout<R: UserRepository>(
        repository: &R,
        command: RegisterUserCommand,
        duration: Duration,
    ) -> Result<UserId, RegisterUserError> {
        tokio::time::timeout(duration, register_user(repository, command))
            .await
            .map_err(|_| RegisterUserError::TimedOut)?
    }
}

pub mod infrastructure {
    use std::{collections::HashMap, sync::Arc};

    use tokio::sync::RwLock;

    use crate::application::{NewUser, RepositoryError, UserId, UserRepository};

    #[derive(Debug, Clone)]
    pub struct InMemoryUserRepository {
        state: Arc<RwLock<State>>,
    }

    #[derive(Debug)]
    struct State {
        next_id: u64,
        users_by_email: HashMap<String, UserId>,
    }

    impl InMemoryUserRepository {
        pub fn new() -> Self {
            Self {
                state: Arc::new(RwLock::new(State {
                    next_id: 1,
                    users_by_email: HashMap::new(),
                })),
            }
        }

        pub async fn len(&self) -> usize {
            self.state.read().await.users_by_email.len()
        }
    }

    impl Default for InMemoryUserRepository {
        fn default() -> Self {
            Self::new()
        }
    }

    impl UserRepository for InMemoryUserRepository {
        async fn email_exists(&self, email: &str) -> Result<bool, RepositoryError> {
            Ok(self.state.read().await.users_by_email.contains_key(email))
        }

        async fn save(&self, user: NewUser) -> Result<UserId, RepositoryError> {
            let mut state = self.state.write().await;

            if state.users_by_email.contains_key(user.email()) {
                return Err(RepositoryError::Conflict);
            }

            let user_id = UserId::new(state.next_id);
            state.next_id += 1;
            state
                .users_by_email
                .insert(user.email().to_owned(), user_id);

            Ok(user_id)
        }
    }
}

impl RegistrationFailure {
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Service(application::RegisterUserError::Repository(
            application::RepositoryError::Unavailable
        )))
    }

    pub fn status_code(&self) -> u16 {
        use application::{RegisterUserError, RepositoryError};
        match self {
            Self::Invalid(_) => 400,
            Self::Service(RegisterUserError::TimedOut) => 504,
            Self::Service(RegisterUserError::DuplicateEmail
                | RegisterUserError::Repository(RepositoryError::Conflict)) => 409,
            Self::Service(RegisterUserError::Repository(RepositoryError::Unavailable)) => 503,
        }
    }
}

pub mod adapters {
    use std::time::Duration;
    use actix_web::{HttpResponse, Responder, http::StatusCode, web};
    use crate::{RegistrationFailure, RegisterUserDto, RegisterUserCommand};
    use crate::application::{UserRepository, register_user_with_timeout};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Response {
        pub status: u16,
        pub body: String,
    }

    pub async fn handle_register_user<R: UserRepository>(
        repository: &R,
        request: RegisterUserDto,
    ) -> Response {
        let result = match RegisterUserCommand::try_from(request) {
            Ok(command) => register_user_with_timeout(repository, command, Duration::from_secs(1))
                .await.map_err(RegistrationFailure::from),
            Err(error) => Err(error.into()),
        };
        match result {
            Ok(id) => Response { status: 201, body: id.value().to_string() },
            Err(error) => Response { status: error.status_code(), body: error.to_string() },
        }
    }

    pub async fn register_user_handler<R>(
        repository: web::Data<R>,
        request: web::Json<RegisterUserDto>,
    ) -> impl Responder
    where
        R: UserRepository + 'static,
    {
        let response = handle_register_user(repository.get_ref(), request.into_inner()).await;
        let status = StatusCode::from_u16(response.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        HttpResponse::build(status).body(response.body)
    }
}

pub fn log_request_received(request_id: &str) {
    tracing::info!(
        event_name = "request.received",
        request_id = %request_id,
        "request received"
    );
}

pub fn log_request_started(
    request_id: &str,
    user_id: Option<&str>,
    attempt: u32,
) {
    tracing::info!(
        event_name = "request.started",
        request_id = %request_id,
        user_id = user_id.unwrap_or("anonymous"),
        attempt,
        "request processing started"
    );
}

#[derive(Clone, Copy)]
pub struct Secret<'a>(&'a str);

impl<'a> Secret<'a> {
    pub fn new(value: &'a str) -> Self {
        Self(value)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Display for Secret<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("[redacted]")
    }
}

impl std::fmt::Debug for Secret<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, formatter)
    }
}

pub fn log_authentication_attempt(request_id: &str, secret: Secret<'_>) {
    tracing::info!(
        event_name = "authentication.attempt",
        request_id = %request_id,
        secret = %secret,
        "authentication attempted"
    );
}

pub fn request_span(request_id: &str, path: &str) -> tracing::Span {
    tracing::info_span!(
        "http.request",
        request_id = %request_id,
        path = %path
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Validation,
    Repository,
    Timeout,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "validation",
            Self::Repository => "repository",
            Self::Timeout => "timeout",
        }
    }
}

pub fn log_request_error(request_id: &str, error_kind: ErrorKind) {
    tracing::error!(
        event_name = "request.failed",
        request_id = %request_id,
        error.kind = error_kind.as_str(),
        "request failed"
    );
}

pub fn register_attempt_event(
    request_id: &str,
    user_id: Option<&str>,
    success: bool,
) {
    tracing::info!(
        event_name = "register.attempt",
        request_id = %request_id,
        user_id = user_id.unwrap_or("anonymous"),
        success,
        "register attempt completed"
    );
}

pub async fn trace_registration<R: application::UserRepository>(
    request_id: &str, repository: &R, input: RegisterUserDto,
) -> adapters::Response {
    let response = in_request_span(
        request_id,
        "/register",
        adapters::handle_register_user(repository, input),
    ).await;
    let success = response.status == 201;
    if !success {
        let kind = match response.status {
            400 => ErrorKind::Validation,
            504 => ErrorKind::Timeout,
            _ => ErrorKind::Repository,
        };
        log_request_error(request_id, kind);
    }
    register_attempt_event(request_id, success.then_some(response.body.as_str()), success);
    response
}

pub async fn in_request_span<F: std::future::Future>(
    request_id: &str,
    path: &str,
    work: F,
) -> F::Output {
    use tracing::Instrument;
    work.instrument(request_span(request_id, path)).await
}
