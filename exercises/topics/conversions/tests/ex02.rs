use conversions::ex02::*;

fn intro() -> Track {
    Track {
        title: String::from("Intro"),
        time: TrackTime(187),
    }
}

#[test]
fn time_is_minutes_and_seconds() {
    assert_eq!(TrackTime(187).to_string(), "3:07", "187 s is 3:07");
}

#[test]
fn short_times_keep_two_digit_seconds() {
    assert_eq!(TrackTime(5).to_string(), "0:05", "pad the seconds with 0");
    assert_eq!(
        TrackTime(600).to_string(),
        "10:00",
        "do not pad the minutes"
    );
}

#[test]
fn track_shows_title_and_time() {
    assert_eq!(format!("{}", intro()), "Intro (3:07)", "title (m:ss)");
}

#[test]
fn numbered_line() {
    assert_eq!(numbered(1, &intro()), "1. Intro (3:07)", "position. track");
}
