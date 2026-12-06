//! Port of validator.js `src/lib/isEthereumAddress.js`.

use crate::js::re;

/// Whether `s` is an Ethereum address: `0x` and 40 hex digits. The checksum is not checked.
///
/// ```
/// assert!(validatorjs_rs::is_ethereum_address("0x683E07492fBDfDA84457C16546ac3f433BFaa128"));
/// assert!(!validatorjs_rs::is_ethereum_address("683E07492fBDfDA84457C16546ac3f433BFaa128"));
/// ```
pub fn is_ethereum_address(s: &str) -> bool {
    re!(r"^(0x)[0-9a-f]{40}$", "i").test(s)
}
