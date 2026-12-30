#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: Option<String>,
}

/// Builds a request from chainable setters.
///
/// ```
/// use rust_daily_lesson::{Request, RequestBuilder};
///
/// let request = RequestBuilder::default()
///     .method("GET")
///     .path("/items")
///     .build();
///
/// assert_eq!(
///     request,
///     Ok(Request {
///         method: "GET".to_owned(),
///         path: "/items".to_owned(),
///         body: None,
///     })
/// );
///
/// assert_eq!(RequestBuilder::new().build(), Err(rust_daily_lesson::BuildError::MissingMethod));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequestBuilder {
    method: Option<String>,
    path: Option<String>,
}

impl RequestBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    MissingMethod,
    MissingPath,
}

impl RequestBuilder {
    pub fn build(self) -> Result<Request, BuildError> {
        let method = self.method.ok_or(BuildError::MissingMethod)?;
        let path = self.path.ok_or(BuildError::MissingPath)?;

        Ok(Request {
            method,
            path,
            body: None,
        })
    }
}

pub struct RawRequest {
    pub method: Option<String>,
    pub path: Option<String>,
    pub body: Option<String>,
}

impl std::convert::TryFrom<RawRequest> for Request {
    type Error = BuildError;

    fn try_from(value: RawRequest) -> Result<Self, Self::Error> {
        let mut request = RequestBuilder {
            method: value.method,
            path: value.path,
        }.build()?;
        request.body = value.body;
        Ok(request)
    }
}
