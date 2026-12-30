use std::num::NonZeroU16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(NonZeroU16);

impl Port {
    pub fn new(value: u16) -> Option<Self> {
        NonZeroU16::new(value).map(Self)
    }

    pub fn value(&self) -> u16 {
        self.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostValidationError {
    Empty,
    InvalidCharacters,
}

fn validate_host(value: &str) -> Result<(), HostValidationError> {
    if value.is_empty() {
        return Err(HostValidationError::Empty);
    }

    if value.contains(char::is_whitespace) {
        return Err(HostValidationError::InvalidCharacters);
    }

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host(String);

impl Host {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Host {
    type Error = HostValidationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        validate_host(value)?;

        Ok(Self(value.to_owned()))
    }
}

impl TryFrom<String> for Host {
    type Error = HostValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        validate_host(value.as_str())?;

        Ok(Self(value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    host: Host,
    port: Port,
}

impl Endpoint {
    pub fn new(host: Host, port: Port) -> Self {
        Self { host, port }
    }

    pub fn host(&self) -> &Host {
        &self.host
    }

    pub fn port(&self) -> Port {
        self.port
    }
}

impl Port {
    pub const LOCAL_DEVELOPMENT: Self = Self(match NonZeroU16::new(8080) {
        Some(port) => port,
        None => NonZeroU16::MIN,
    });
}

impl Host {
    pub fn localhost() -> Self {
        Self("localhost".to_owned())
    }
}

impl Default for Endpoint {
    fn default() -> Self {
        Self::new(Host::localhost(), Port::LOCAL_DEVELOPMENT)
    }
}

impl std::fmt::Display for Endpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.host().as_str(), self.port().value())
    }
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigLoadError {
    #[error("port must be positive")]
    ZeroPort,
    #[error("missing APP_PORT")]
    MissingEnvironment,
    #[error("invalid APP_PORT")]
    InvalidPort(#[from] std::num::ParseIntError),
    #[error("failed to read config file")]
    FileRead(#[from] std::io::Error),
}

impl ConfigLoadError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::ZeroPort => "zero_port",
            Self::MissingEnvironment => "missing_environment",
            Self::InvalidPort(_) => "invalid_port",
            Self::FileRead(_) => "file_read",
        }
    }
}

pub fn parse_port(value: &str) -> Result<u16, ConfigLoadError> {
    Port::new(value.parse()?).map(|port| port.value()).ok_or(ConfigLoadError::ZeroPort)
}

pub fn read_setting(path: &std::path::Path) -> Result<String, ConfigLoadError> {
    Ok(std::fs::read_to_string(path)?)
}

#[cfg(test)]
#[test]
fn missing_file_keeps_its_cause() {
    use std::error::Error;
    use std::io;
    let err = read_setting(std::path::Path::new("absent/config")).unwrap_err();
    let cause = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(cause.kind(), io::ErrorKind::NotFound);
}
