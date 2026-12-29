//! Exercise 04: default arguments become a builder.
//!
//! Goal: Rust has no default or keyword arguments. A builder is a second struct
//! that starts with the defaults; each method changes one and hands the builder
//! back, so calls chain. `build` then checks the values and makes the result.
//!
//! Python original:
//!
//! ```text
//! from dataclasses import dataclass
//!
//! @dataclass
//! class Config:
//!     host: str
//!     port: int
//!     timeout_secs: int
//!     tls: bool
//!
//!     def url(self):
//!         scheme = "https" if self.tls else "http"
//!         return f"{scheme}://{self.host}:{self.port}"
//!
//! def configure(host, port=8080, timeout_secs=30, tls=False):
//!     if timeout_secs == 0:
//!         raise ValueError("timeout must be positive")
//!     return Config(host, port, timeout_secs, tls)
//!
//! configure("example.com", tls=True)
//! ```
//!
//! In Rust: `Config::builder("example.com").tls(true).build()`
//!
//! Run: `cargo test --offline -p python-patterns --test ex04`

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
    /// Start with the defaults: port 8080, timeout 30, no TLS.
    pub fn builder(host: &str) -> ConfigBuilder {
        todo!()
    }

    /// For example `http://localhost:8080`, or `https://...` with TLS.
    pub fn url(&self) -> String {
        todo!()
    }
}

#[allow(unused_mut)] // Only here while the bodies are `todo!()`.
impl ConfigBuilder {
    // `mut self` takes ownership of the builder and lets you change it.

    pub fn port(mut self, port: u16) -> Self {
        todo!()
    }

    pub fn timeout_secs(mut self, seconds: u32) -> Self {
        todo!()
    }

    pub fn tls(mut self, enabled: bool) -> Self {
        todo!()
    }

    /// Error "timeout must be positive" when the timeout is 0.
    pub fn build(self) -> Result<Config, String> {
        todo!()
    }
}
