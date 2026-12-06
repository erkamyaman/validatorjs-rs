//! Port of validator.js `src/lib/isBoolean.js`.

/// Options for [`is_boolean`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BooleanOptions {
    /// Also accept `yes` and `no`, and any case. Default `false`.
    pub loose: bool,
}

/// Whether `s` is `true`, `false`, `1` or `0` (loose: also `yes` and `no`, any case).
///
/// ```
/// use validatorjs_rs::{is_boolean, BooleanOptions};
/// assert!(is_boolean("true", &BooleanOptions::default()));
/// assert!(!is_boolean("True", &BooleanOptions::default()));
/// assert!(is_boolean("YES", &BooleanOptions { loose: true }));
/// ```
pub fn is_boolean(s: &str, options: &BooleanOptions) -> bool {
    const STRICT: [&str; 4] = ["true", "false", "1", "0"];
    const LOOSE: [&str; 6] = ["true", "false", "1", "0", "yes", "no"];
    if options.loose {
        LOOSE.contains(&s.to_lowercase().as_str())
    } else {
        STRICT.contains(&s)
    }
}
