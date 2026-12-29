//! Solution 01: make code testable.

/// Why a bill cannot be split.
#[derive(Debug, PartialEq)]
pub enum BillError {
    NoPeople,
}

/// Splits `total_cents` over `people`; the larger shares come first.
pub fn split_bill(total_cents: u64, people: usize) -> Result<Vec<u64>, BillError> {
    // Handle the edge case first: dividing by zero would panic.
    if people == 0 {
        return Err(BillError::NoPeople);
    }
    let share = total_cents / people as u64;
    let rest = (total_cents % people as u64) as usize;

    // The first `rest` people pay 1 cent more than the others.
    let mut shares = Vec::new();
    for i in 0..people {
        if i < rest {
            shares.push(share + 1);
        } else {
            shares.push(share);
        }
    }
    Ok(shares)
}

/// 1234 becomes "12.34" and 5 becomes "0.05".
pub fn format_cents(cents: u64) -> String {
    // It returns a `String` instead of printing, so a test can look at it.
    // `{:02}` pads with zeros to two digits, like Python's `:02`.
    format!("{}.{:02}", cents / 100, cents % 100)
}
