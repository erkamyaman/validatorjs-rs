//! Port of validator.js `src/lib/isMACAddress.js`.

use crate::js::re;

/// A MAC address size for [`is_mac_address`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MacEui {
    /// EUI-48: six octets.
    Eui48,
    /// EUI-64: eight octets.
    Eui64,
}

/// Options for [`is_mac_address`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MacAddressOptions {
    /// Require the hex digits with no separators at all. Default `false`.
    pub no_separators: bool,
    /// Accept only this size. Default `None`: either.
    pub eui: Option<MacEui>,
}

/// Whether `s` is a MAC address, with `:`, `-` or space separators, dotted groups of four, or
/// (with `no_separators`) bare hex digits.
///
/// ```
/// use validatorjs_rs::{is_mac_address, MacAddressOptions, MacEui};
/// assert!(is_mac_address("ab:ab:ab:ab:ab:ab", &MacAddressOptions::default()));
/// assert!(is_mac_address("01:02:03:04:05:06:07:ab", &MacAddressOptions::default()));
/// let opts = MacAddressOptions { eui: Some(MacEui::Eui48), ..Default::default() };
/// assert!(!is_mac_address("01:02:03:04:05:06:07:ab", &opts));
/// ```
pub fn is_mac_address(s: &str, options: &MacAddressOptions) -> bool {
    let no_seps_48 = || re!(r"^([0-9a-fA-F]){12}$").test(s);
    let no_seps_64 = || re!(r"^([0-9a-fA-F]){16}$").test(s);
    let eui_48 = || {
        re!(r"^(?:[0-9a-fA-F]{2}([-:\s]))([0-9a-fA-F]{2}\1){4}([0-9a-fA-F]{2})$").test(s)
            || re!(r"^([0-9a-fA-F]{4}\.){2}([0-9a-fA-F]{4})$").test(s)
    };
    let eui_64 = || {
        re!(r"^(?:[0-9a-fA-F]{2}([-:\s]))([0-9a-fA-F]{2}\1){6}([0-9a-fA-F]{2})$").test(s)
            || re!(r"^([0-9a-fA-F]{4}\.){3}([0-9a-fA-F]{4})$").test(s)
    };
    match (options.no_separators, options.eui) {
        (true, Some(MacEui::Eui48)) => no_seps_48(),
        (true, Some(MacEui::Eui64)) => no_seps_64(),
        (true, None) => no_seps_48() || no_seps_64(),
        (false, Some(MacEui::Eui48)) => eui_48(),
        (false, Some(MacEui::Eui64)) => eui_64(),
        (false, None) => eui_48() || eui_64(),
    }
}
