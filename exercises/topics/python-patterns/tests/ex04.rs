use python_patterns::ex04::*;

#[test]
fn defaults() {
    let expected = Config {
        host: "localhost".to_string(),
        port: 8080,
        timeout_secs: 30,
        tls: false,
    };
    assert_eq!(Config::builder("localhost").build(), Ok(expected));
}

#[test]
fn setters_chain() {
    let config = Config::builder("db")
        .port(5432)
        .timeout_secs(5)
        .tls(true)
        .build()
        .expect("these values are valid");
    assert_eq!(config.port, 5432);
    assert_eq!(config.timeout_secs, 5);
    assert!(config.tls);
}

#[test]
fn zero_timeout_is_rejected() {
    let result = Config::builder("db").timeout_secs(0).build();
    assert_eq!(result, Err("timeout must be positive".to_string()));
}

#[test]
fn urls() {
    let plain = Config::builder("localhost").build().expect("defaults");
    assert_eq!(plain.url(), "http://localhost:8080");
    let secure = Config::builder("example.com")
        .tls(true)
        .port(443)
        .build()
        .expect("valid values");
    assert_eq!(secure.url(), "https://example.com:443");
}
