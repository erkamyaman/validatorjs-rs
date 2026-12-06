//! Port of validator.js `src/lib/isLatLong.js`.

use crate::js::re;

/// Options for [`is_lat_long`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LatLongOptions {
    /// Read degrees, minutes and seconds (`40° 26′ 46″ N`) instead of decimal degrees.
    /// Default `false`.
    pub check_dms: bool,
}

/// Whether `s` is a `latitude,longitude` pair, optionally in parentheses. Only the first two
/// comma-separated parts are checked.
///
/// ```
/// use validatorjs_rs::{is_lat_long, LatLongOptions};
/// assert!(is_lat_long("(-17.738223, 85.605469)", &LatLongOptions::default()));
/// assert!(!is_lat_long("91,0", &LatLongOptions::default()));
/// let dms = LatLongOptions { check_dms: true };
/// assert!(is_lat_long("40° 26′ 46″ N, 79° 58′ 56″ W", &dms));
/// ```
pub fn is_lat_long(s: &str, options: &LatLongOptions) -> bool {
    if !s.contains(',') {
        return false;
    }
    let mut parts = s.split(',');
    let lat = parts.next().unwrap_or_default();
    let long = parts.next().unwrap_or_default();
    if (lat.starts_with('(') && !long.ends_with(')'))
        || (long.ends_with(')') && !lat.starts_with('('))
    {
        return false;
    }
    if options.check_dms {
        re!(r"^(([1-8]?\d)\D+([1-5]?\d|60)\D+([1-5]?\d|60)(\.\d+)?|90\D+0\D+0)\D+[NSns]?$", "i").test(lat)
            && re!(r"^\s*([1-7]?\d{1,2}\D+([1-5]?\d|60)\D+([1-5]?\d|60)(\.\d+)?|180\D+0\D+0)\D+[EWew]?$", "i").test(long)
    } else {
        re!(r"^\(?[+-]?(90(\.0+)?|[1-8]?\d(\.\d+)?)$").test(lat)
            && re!(r"^\s?[+-]?(180(\.0+)?|1[0-7]\d(\.\d+)?|\d{1,2}(\.\d+)?)\)?$").test(long)
    }
}
