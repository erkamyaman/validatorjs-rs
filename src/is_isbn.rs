//! Port of validator.js `src/lib/isISBN.js`.

use crate::js::re;

/// An ISBN version for [`is_isbn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsbnVersion {
    /// ISBN-10.
    Isbn10,
    /// ISBN-13.
    Isbn13,
}

/// Options for [`is_isbn`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IsbnOptions {
    /// The version the ISBN must be. Default: either.
    pub version: Option<IsbnVersion>,
}

/// Whether `s` is an ISBN (spaces and hyphens allowed) with a valid check digit.
///
/// ```
/// use validatorjs_rs::{is_isbn, IsbnOptions, IsbnVersion};
/// assert!(is_isbn("3-8362-2119-5", &IsbnOptions::default()));
/// assert!(is_isbn("978-3-8362-2119-1", &IsbnOptions::default()));
/// assert!(!is_isbn("978-3-8362-2119-1", &IsbnOptions { version: Some(IsbnVersion::Isbn10) }));
/// ```
pub fn is_isbn(s: &str, options: &IsbnOptions) -> bool {
    let Some(version) = options.version else {
        return [IsbnVersion::Isbn10, IsbnVersion::Isbn13]
            .into_iter()
            .any(|v| is_isbn(s, &IsbnOptions { version: Some(v) }));
    };
    let sanitized = re!(r"[\s-]+", "g").replace(s, true, "");
    let digit = |i: usize| u32::from(sanitized.as_bytes()[i] - b'0');
    match version {
        IsbnVersion::Isbn10 => {
            if !re!(r"^(?:[0-9]{9}X|[0-9]{10})$").test(&sanitized) {
                return false;
            }
            let mut checksum: u32 = (0..9).map(|i| (i as u32 + 1) * digit(i)).sum();
            checksum += 10
                * if sanitized.ends_with('X') {
                    10
                } else {
                    digit(9)
                };
            checksum.is_multiple_of(11)
        }
        IsbnVersion::Isbn13 => {
            if !re!(r"^(?:[0-9]{13})$").test(&sanitized) {
                return false;
            }
            let checksum: u32 = (0..12).map(|i| [1, 3][i % 2] * digit(i)).sum();
            digit(12) == (10 - checksum % 10) % 10
        }
    }
}
