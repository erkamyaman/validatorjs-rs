//! Port of validator.js `src/lib/isAbaRouting.js`.

use crate::js::re;

/// Whether `s` is an ABA routing transit number: 9 digits outside the reserved series, with a
/// valid checksum.
///
/// ```
/// use validatorjs_rs::is_aba_routing;
/// assert!(is_aba_routing("322070381"));
/// assert!(!is_aba_routing("322070382"));
/// ```
pub fn is_aba_routing(s: &str) -> bool {
    if !re!(r"^(?!(1[3-9])|(20)|(3[3-9])|(4[0-9])|(5[0-9])|(60)|(7[3-9])|(8[1-9])|(9[0-2])|(9[3-9]))[0-9]{9}$").test(s) {
        return false;
    }
    let checksum: u32 = s
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * [3, 7, 1][i % 3])
        .sum();
    checksum.is_multiple_of(10)
}
