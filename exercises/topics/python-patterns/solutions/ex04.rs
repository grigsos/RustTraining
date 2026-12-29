//! Solution 04: default arguments as a builder.

#[derive(Debug, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub timeout_secs: u32,
    pub tls: bool,
}

pub struct ConfigBuilder {
    pub host: String,
    pub port: u16,
    pub timeout_secs: u32,
    pub tls: bool,
}

impl Config {
    /// The required value is an argument; the defaults live here.
    pub fn builder(host: &str) -> ConfigBuilder {
        ConfigBuilder {
            host: host.to_string(),
            port: 8080,
            timeout_secs: 30,
            tls: false,
        }
    }

    /// The address as text.
    pub fn url(&self) -> String {
        let scheme = if self.tls { "https" } else { "http" };
        format!("{scheme}://{}:{}", self.host, self.port)
    }
}

impl ConfigBuilder {
    // Each setter owns the builder, changes one field and gives it back.

    pub fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub fn timeout_secs(mut self, seconds: u32) -> Self {
        self.timeout_secs = seconds;
        self
    }

    pub fn tls(mut self, enabled: bool) -> Self {
        self.tls = enabled;
        self
    }

    /// Check the values, then move them into the finished `Config`.
    pub fn build(self) -> Result<Config, String> {
        if self.timeout_secs == 0 {
            return Err("timeout must be positive".to_string());
        }
        Ok(Config {
            host: self.host, // moved, not copied: `self` is used up
            port: self.port,
            timeout_secs: self.timeout_secs,
            tls: self.tls,
        })
    }
}
