//! Solution 05: formatting.

pub fn ticket_code(number: u32) -> String {
    format!("#{number:05}") // pad with zeros to width 5
}

pub fn hex_colour(red: u8, green: u8, blue: u8) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}") // x = lowercase hex
}

pub fn menu_line(item: &str, price: f64) -> String {
    // Unlike Python there is no trailing `f`: the type is already known.
    format!("{item:<8}|{price:>7.2}")
}

pub fn progress(done: u32, total: u32) -> String {
    // Only names can go inside `{}`, not expressions, so compute first.
    let percent = f64::from(done) / f64::from(total) * 100.0;
    format!("{done}/{total} ({percent:.1}%)")
}
