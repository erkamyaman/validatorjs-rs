//! Port of validator.js `src/lib/isISO6346.js`.

use crate::js::re;

/// Whether `s` is an ISO 6346 shipping container code (any case): owner code, category `U`,
/// six digits and a check digit, or a `J`/`Z` equipment code. An 11-character code must carry a
/// correct check digit.
///
/// ```
/// assert!(validatorjs_rs::is_iso6346("HLXU2008419"));
/// assert!(!validatorjs_rs::is_iso6346("HLXU2008418"));
/// assert!(validatorjs_rs::is_freight_container_id("hlxu2008419"));
/// ```
pub fn is_iso6346(s: &str) -> bool {
    let upper = s.to_uppercase();
    if !re!(r"^[A-Z]{3}(U[0-9]{7})|([J,Z][0-9]{6,7})$").test(&upper) {
        return false;
    }
    let units: Vec<u16> = upper.encode_utf16().collect();
    if units.len() != 11 {
        return true;
    }
    let mut sum: i64 = 0;
    for (i, &unit) in units[..10].iter().enumerate() {
        let value = if (u16::from(b'0')..=u16::from(b'9')).contains(&unit) {
            i64::from(unit - u16::from(b'0'))
        } else {
            let letter = i64::from(unit) - 55;
            match letter {
                ..11 => letter,
                11..=20 => 12 + letter % 11,
                21..=30 => 23 + letter % 21,
                _ => 34 + letter % 31,
            }
        };
        sum += value * (1 << i);
    }
    let mut check = sum % 11;
    if check == 10 {
        check = 0;
    }
    // `Number(str[10])`: a whitespace character reads as 0.
    let last = units[10];
    let digit = match char::from_u32(u32::from(last)) {
        Some(c) if c.is_ascii_digit() => i64::from(last - u16::from(b'0')),
        Some(c) if crate::js::is_space(c) => 0,
        _ => return false,
    };
    digit == check
}

pub use is_iso6346 as is_freight_container_id;
