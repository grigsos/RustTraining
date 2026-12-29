use enums::ex03::*;

#[test]
fn temperatures() {
    assert_eq!(status(Reading::Temperature(-1)), "freezing", "below 0");
    assert_eq!(status(Reading::Temperature(31)), "hot", "above 30");
}

#[test]
fn temperature_limits_are_ok() {
    assert_eq!(status(Reading::Temperature(0)), "ok", "0 is not below 0");
    assert_eq!(status(Reading::Temperature(30)), "ok", "30 is not above 30");
}

#[test]
fn humidity_and_offline() {
    assert_eq!(status(Reading::Humidity(71)), "damp", "above 70");
    assert_eq!(status(Reading::Humidity(70)), "ok", "70 is still fine");
    assert_eq!(status(Reading::Offline), "no signal", "nothing to read");
}

#[test]
fn attention_needed() {
    assert!(needs_attention(Reading::Offline), "offline needs a visit");
    assert!(needs_attention(Reading::Temperature(-5)), "too cold");
    assert!(needs_attention(Reading::Temperature(45)), "too hot");
}

#[test]
fn no_attention_needed() {
    assert!(!needs_attention(Reading::Temperature(20)), "comfortable");
    assert!(
        !needs_attention(Reading::Humidity(99)),
        "humidity never counts"
    );
}
