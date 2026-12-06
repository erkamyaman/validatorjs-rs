//! Port of validator.js `src/lib/toInt.js`.

/// `parseInt(s, radix)`: leading whitespace and a sign are skipped, then the longest run of
/// digits in `radix` is read. `radix` is 2 to 36, or 0 to read decimal unless the digits start
/// with `0x`; a radix of 16 also skips a `0x` prefix. `NaN` when no digit is read or the radix
/// is out of range.
///
/// ```
/// use validatorjs_rs::to_int;
/// assert_eq!(to_int("123abc", 10), 123.0);
/// assert_eq!(to_int(" -0x1F", 16), -31.0);
/// assert_eq!(to_int("0x1F", 0), 31.0);
/// assert!(to_int("abc", 10).is_nan());
/// ```
pub fn to_int(s: &str, radix: i32) -> f64 {
    crate::js::parse_int(s, radix)
}
