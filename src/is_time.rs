//! Port of validator.js `src/lib/isTime.js`.

use crate::js::re;

/// The clock [`is_time`] reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HourFormat {
    /// `0:00` to `23:59` (validator.js `hour24`).
    #[default]
    Hour24,
    /// `1:00 AM` to `12:59 PM` (validator.js `hour12`).
    Hour12,
}

/// Whether [`is_time`] wants seconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimeMode {
    /// Hours and minutes only (validator.js `default`).
    #[default]
    Default,
    /// Hours, minutes and seconds (validator.js `withSeconds`).
    WithSeconds,
    /// Hours and minutes, seconds allowed (validator.js `withOptionalSeconds`).
    WithOptionalSeconds,
}

/// Options for [`is_time`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeOptions {
    /// 24-hour or 12-hour clock. Default [`HourFormat::Hour24`].
    pub hour_format: HourFormat,
    /// Whether seconds are required, allowed or not allowed. Default [`TimeMode::Default`].
    pub mode: TimeMode,
}

/// Whether `s` is a time of day such as `13:45`, `1:45:10 PM`.
///
/// ```
/// use validatorjs_rs::{is_time, HourFormat, TimeMode, TimeOptions};
/// assert!(is_time("23:59", &TimeOptions::default()));
/// assert!(!is_time("24:00", &TimeOptions::default()));
/// let twelve = TimeOptions { hour_format: HourFormat::Hour12, mode: TimeMode::WithSeconds };
/// assert!(is_time("11:59:59 PM", &twelve));
/// ```
pub fn is_time(s: &str, options: &TimeOptions) -> bool {
    let re = match (options.hour_format, options.mode) {
        (HourFormat::Hour24, TimeMode::Default) => re!(r"^([01]?[0-9]|2[0-3]):([0-5][0-9])$"),
        (HourFormat::Hour24, TimeMode::WithSeconds) => {
            re!(r"^([01]?[0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9])$")
        }
        (HourFormat::Hour24, TimeMode::WithOptionalSeconds) => {
            re!(r"^([01]?[0-9]|2[0-3]):([0-5][0-9])(?::([0-5][0-9]))?$")
        }
        (HourFormat::Hour12, TimeMode::Default) => re!(r"^(0?[1-9]|1[0-2]):([0-5][0-9]) (A|P)M$"),
        (HourFormat::Hour12, TimeMode::WithSeconds) => {
            re!(r"^(0?[1-9]|1[0-2]):([0-5][0-9]):([0-5][0-9]) (A|P)M$")
        }
        (HourFormat::Hour12, TimeMode::WithOptionalSeconds) => {
            re!(r"^(0?[1-9]|1[0-2]):([0-5][0-9])(?::([0-5][0-9]))? (A|P)M$")
        }
    };
    re.test(s)
}
