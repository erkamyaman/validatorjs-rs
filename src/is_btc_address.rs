//! Port of validator.js `src/lib/isBtcAddress.js`.

use crate::js::re;

/// Whether `s` is a Bitcoin address: bech32 (`bc1`, `tb1`, taproot `bc1p`, `tb1p`) or base58
/// (`1`, `2`, `3`, `m`).
///
/// ```
/// assert!(validatorjs_rs::is_btc_address("1MUz4VMYui5qY1mxUiG8BQ1Luv6tqkvaiL"));
/// assert!(validatorjs_rs::is_btc_address("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"));
/// assert!(!validatorjs_rs::is_btc_address("4J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy"));
/// ```
pub fn is_btc_address(s: &str) -> bool {
    re!(r"^(bc1|tb1|bc1p|tb1p)[ac-hj-np-z02-9]{39,58}$").test(s)
        || re!(r"^(1|2|3|m)[A-HJ-NP-Za-km-z1-9]{25,39}$").test(s)
}
