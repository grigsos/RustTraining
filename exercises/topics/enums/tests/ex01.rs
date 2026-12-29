use enums::ex01::*;

#[test]
fn red_to_green() {
    assert_eq!(
        next_light(Light::Red),
        Light::Green,
        "after red comes green"
    );
}

#[test]
fn green_to_yellow() {
    assert_eq!(
        next_light(Light::Green),
        Light::Yellow,
        "green turns yellow"
    );
}

#[test]
fn yellow_to_red() {
    assert_eq!(next_light(Light::Yellow), Light::Red, "yellow turns red");
}

#[test]
fn durations() {
    assert_eq!(seconds(Light::Red), 30, "red lasts 30 seconds");
    assert_eq!(seconds(Light::Yellow), 5, "yellow lasts 5 seconds");
    assert_eq!(seconds(Light::Green), 25, "green lasts 25 seconds");
}
