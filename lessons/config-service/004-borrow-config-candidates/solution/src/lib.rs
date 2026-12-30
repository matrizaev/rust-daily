#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub service_url: String,
    pub max_connections: usize,
    pub use_tls: bool,
    pub timeout_seconds: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            service_url: "http://localhost:8080".to_owned(),
            max_connections: 32,
            use_tls: false,
            timeout_seconds: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    EmptyServiceUrl,
    ZeroConnections,
}

impl Config {
    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }

    pub fn with_service_url(mut self, service_url: impl Into<String>) -> Self {
        self.service_url = service_url.into();
        self
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.service_url.is_empty() {
            return Err(ConfigError::EmptyServiceUrl);
        }

        if self.max_connections == 0 {
            return Err(ConfigError::ZeroConnections);
        }

        Ok(())
    }
}

pub fn first_valid_config(configs: &[Config]) -> Option<&Config> {
    configs.iter().find(|config| config.validate().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_borrows_the_first_valid_entry() {
        let candidates = [
            Config::default().with_service_url(""),
            Config::default(),
            Config::default(),
        ];
        let selected = first_valid_config(&candidates).unwrap();
        assert!(std::ptr::eq(selected, &candidates[1]));
        assert_eq!(first_valid_config(&[]), None);
    }
}
