//! Port of validator.js `src/lib/isBefore.js`.

use crate::is_after::comparison_time;
use crate::to_date;

/// Options for [`is_before`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BeforeOptions {
    /// The date to compare against, read by [`to_date`]. Default `None`: the current time.
    pub comparison_date: Option<String>,
}

/// Whether the date `s` (as [`to_date`] reads it) is strictly before the comparison date.
/// An unreadable date on either side gives `false`.
///
/// ```
/// use validatorjs_rs::{is_before, BeforeOptions};
/// let opts = BeforeOptions { comparison_date: Some("08/04/2011".into()) };
/// assert!(is_before("2011-08-03", &opts));
/// assert!(!is_before("2011-08-05", &opts));
/// assert!(is_before("2000-01-01", &BeforeOptions::default()));
/// ```
pub fn is_before(s: &str, options: &BeforeOptions) -> bool {
    let comparison = comparison_time(options.comparison_date.as_deref());
    matches!((to_date(s), comparison), (Some(a), Some(b)) if a < b)
}
