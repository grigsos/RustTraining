//! Solution 04: write your own tests.

/// Why a username is rejected.
#[derive(Debug, PartialEq)]
pub enum UsernameError {
    Empty,
    TooLong,
    BadCharacter(char),
}

/// Trims, lowercases and validates a username.
pub fn normalize_username(raw: &str) -> Result<String, UsernameError> {
    // `trim` borrows a part of `raw`; `to_lowercase` makes a new `String`.
    let name = raw.trim().to_lowercase();

    if name.is_empty() {
        return Err(UsernameError::Empty);
    }
    // `len()` counts bytes, `chars().count()` counts characters.
    if name.chars().count() > 12 {
        return Err(UsernameError::TooLong);
    }
    for c in name.chars() {
        if !(c.is_ascii_alphanumeric() || c == '_') {
            return Err(UsernameError::BadCharacter(c));
        }
    }
    Ok(name)
}

// Unit tests live next to the code and can also see private items.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercases_and_trims() {
        assert_eq!(normalize_username("  Ada "), Ok("ada".to_string()));
    }

    #[test]
    fn only_spaces_is_empty() {
        assert_eq!(normalize_username("   "), Err(UsernameError::Empty));
    }

    #[test]
    fn length_boundary() {
        assert!(normalize_username(&"a".repeat(12)).is_ok());
        assert_eq!(
            normalize_username(&"a".repeat(13)),
            Err(UsernameError::TooLong)
        );
    }

    #[test]
    fn space_in_the_middle_is_bad() {
        assert_eq!(
            normalize_username("a b"),
            Err(UsernameError::BadCharacter(' '))
        );
    }
}
