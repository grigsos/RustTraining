//! Solution 02: `pub` or private, and `pub(crate)`.

pub mod cinema {
    // A private module: code outside `cinema` cannot name anything in it.
    mod rules {
        // No `pub`: only `rules` itself can see these.
        const CHILD: u32 = 600;
        const ADULT: u32 = 1000;
        const SENIOR: u32 = 800;

        // `pub(crate)` means "anywhere in this crate, but not in other crates".
        // Because `rules` is private, `cinema` is the furthest it can be
        // reached from here.
        pub(crate) fn price_for(age: u32) -> u32 {
            match age {
                0..12 => CHILD,
                65.. => SENIOR,
                _ => ADULT,
            }
        }
    }

    /// The price of one ticket.
    pub fn price_cents(age: u32) -> u32 {
        rules::price_for(age)
    }

    /// The sum of all tickets, with the group discount.
    pub fn group_total_cents(ages: &[u32]) -> u32 {
        let mut total = 0;
        for &age in ages {
            total += rules::price_for(age);
        }
        if ages.len() >= 4 {
            total * 9 / 10
        } else {
            total
        }
    }
}
