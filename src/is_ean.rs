//! Port of validator.js `src/lib/isEAN.js`.

use crate::js::re;

/// Whether `s` is an EAN-8, EAN-13 or EAN-14 barcode number with a valid check digit.
///
/// ```
/// use validatorjs_rs::is_ean;
/// assert!(is_ean("9421023610112"));
/// assert!(is_ean("73513537"));
/// assert!(!is_ean("9421023610113"));
/// ```
pub fn is_ean(s: &str) -> bool {
    if !re!(r"^(\d{8}|\d{13}|\d{14})$").test(s) {
        return false;
    }
    let digits: Vec<u32> = s.bytes().map(|b| u32::from(b - b'0')).collect();
    let (check, body) = digits.split_last().unwrap_or((&0, &[]));
    let odd_weight = if matches!(digits.len(), 8 | 14) { 3 } else { 1 };
    let checksum: u32 = body
        .iter()
        .enumerate()
        .map(|(i, d)| {
            d * if i % 2 == 0 {
                odd_weight
            } else {
                4 - odd_weight
            }
        })
        .sum();
    let remainder = 10 - checksum % 10;
    *check == if remainder < 10 { remainder } else { 0 }
}
