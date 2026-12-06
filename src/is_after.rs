//! Port of validator.js `src/lib/isAfter.js`.

use crate::to_date;

/// Options for [`is_after`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AfterOptions {
    /// The date to compare against, read by [`to_date`]. Default `None`: the current time.
    pub comparison_date: Option<String>,
}

/// The default comparison date: now, in whole seconds (validator.js reads it back from
/// `Date().toString()`, which drops the milliseconds).
pub(crate) fn now_in_seconds() -> f64 {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs() as f64);
    since * 1000.0
}

pub(crate) fn comparison_time(comparison_date: Option<&str>) -> Option<f64> {
    match comparison_date {
        Some(d) => to_date(d),
        None => Some(now_in_seconds()),
    }
}

/// Whether the date `s` (as [`to_date`] reads it) is strictly after the comparison date.
/// An unreadable date on either side gives `false`.
///
/// ```
/// use validatorjs_rs::{is_after, AfterOptions};
/// let opts = AfterOptions { comparison_date: Some("2011-08-03".into()) };
/// assert!(is_after("2011-08-04", &opts));
/// assert!(!is_after("2011-08-03", &opts));
/// assert!(!is_after("not a date", &opts));
/// ```
pub fn is_after(s: &str, options: &AfterOptions) -> bool {
    let comparison = comparison_time(options.comparison_date.as_deref());
    matches!((to_date(s), comparison), (Some(a), Some(b)) if a > b)
}
