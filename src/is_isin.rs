//! Port of validator.js `src/lib/isISIN.js`.

use crate::js::re;

/// Whether `s` is an ISIN (International Securities Identification Number) with a valid check
/// digit.
///
/// ```
/// use validatorjs_rs::is_isin;
/// assert!(is_isin("US0378331005"));
/// assert!(!is_isin("US0378331004"));
/// ```
pub fn is_isin(s: &str) -> bool {
    if !re!(r"^[A-Z]{2}[0-9A-Z]{9}[0-9]$").test(s) {
        return false;
    }
    let bytes = s.as_bytes();
    let mut double = true;
    let mut sum = 0;
    let mut add = |digit: u32| {
        sum += match (double, digit >= 5) {
            (true, true) => 1 + (digit - 5) * 2,
            (true, false) => digit * 2,
            (false, _) => digit,
        };
        double = !double;
    };
    for &b in bytes[..bytes.len() - 1].iter().rev() {
        if b.is_ascii_uppercase() {
            let value = u32::from(b) - 55;
            add(value % 10);
            add(value / 10);
        } else {
            add(u32::from(b - b'0'));
        }
    }
    let check = sum.div_ceil(10) * 10 - sum;
    u32::from(bytes[bytes.len() - 1] - b'0') == check
}
