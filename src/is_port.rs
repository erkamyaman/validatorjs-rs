//! Port of validator.js `src/lib/isPort.js`.

use crate::is_int::{IntOptions, is_int};

/// Whether `s` is a port number: an integer from 0 to 65535 without leading zeroes.
///
/// ```
/// use validatorjs_rs::is_port;
/// assert!(is_port("8080"));
/// assert!(!is_port("65536"));
/// assert!(!is_port("080"));
/// ```
pub fn is_port(s: &str) -> bool {
    let options = IntOptions {
        allow_leading_zeroes: false,
        min: Some(0.0),
        max: Some(65535.0),
        ..IntOptions::default()
    };
    is_int(s, &options)
}
