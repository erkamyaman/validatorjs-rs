//! Port of validator.js `src/lib/isIMEI.js`.

use crate::js::re;

/// Options for [`is_imei`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImeiOptions {
    /// Require the hyphenated form `NN-NNNNNN-NNNNNN-N` instead of 15 plain digits. Default
    /// `false`.
    pub allow_hyphens: bool,
}

/// Whether `s` is an IMEI: 15 digits (or the hyphenated form) with a valid Luhn check digit.
///
/// ```
/// use validatorjs_rs::{is_imei, ImeiOptions};
/// assert!(is_imei("352099001761481", &ImeiOptions::default()));
/// assert!(!is_imei("352099001761482", &ImeiOptions::default()));
/// assert!(is_imei("35-209900-176148-1", &ImeiOptions { allow_hyphens: true }));
/// ```
pub fn is_imei(s: &str, options: &ImeiOptions) -> bool {
    let shape = if options.allow_hyphens {
        re!(r"^\d{2}-\d{6}-\d{6}-\d{1}$")
    } else {
        re!(r"^[0-9]{15}$")
    };
    if !shape.test(s) {
        return false;
    }
    let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    let mut sum = 0;
    let mut mul = 2;
    for &d in digits[..14].iter().rev() {
        let tp = d * mul;
        sum += if tp >= 10 { tp % 10 + 1 } else { tp };
        mul = if mul == 1 { 2 } else { 1 };
    }
    (10 - sum % 10) % 10 == digits[14]
}
