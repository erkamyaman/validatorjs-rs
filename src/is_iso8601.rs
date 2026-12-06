//! Port of validator.js `src/lib/isISO8601.js`.

use crate::js::re;

/// Options for [`is_iso8601`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Iso8601Options {
    /// Also reject dates that do not exist, such as `2009-02-29` or day 366 of a common year.
    /// Default `false`.
    pub strict: bool,
    /// Require `T` between the date and the time (no whitespace). Default `false`.
    pub strict_separator: bool,
}

fn is_leap(year: f64) -> bool {
    (year % 4.0 == 0.0 && year % 100.0 != 0.0) || year % 400.0 == 0.0
}

fn number(s: &Option<String>) -> f64 {
    s.as_deref().map_or(0.0, |d| {
        if d.is_empty() {
            0.0
        } else {
            d.parse().unwrap_or(f64::NAN)
        }
    })
}

fn is_valid_date(s: &str) -> bool {
    if let Some(m) = re!(r"^(\d{4})-?(\d{3})([ T]{1}\.*|$)").exec(s) {
        let (year, day) = (number(&m[1]), number(&m[2]));
        return day <= if is_leap(year) { 366.0 } else { 365.0 };
    }
    let Some(m) = re!(r"(\d{4})-?(\d{0,2})-?(\d*)").exec(s) else {
        return false;
    };
    let (year, month, day) = (number(&m[1]), number(&m[2]), number(&m[3]));
    if month == 0.0 || day == 0.0 {
        return true;
    }
    // validator.js checks with `new Date(`${year}-${MM}-${DD}`)`: a year under 100 prints with
    // fewer than 4 digits and V8 reads it as a two-digit year (1950 to 2049), so it never
    // matches; years 100 to 999 are read as local time, taken here as UTC.
    if year < 100.0 || !(1.0..=12.0).contains(&month) {
        return false;
    }
    let days = match month as u32 {
        2 if is_leap(year) => 29.0,
        2 => 28.0,
        4 | 6 | 9 | 11 => 30.0,
        _ => 31.0,
    };
    (1.0..=days).contains(&day)
}

/// Whether `s` is an ISO 8601 date, optionally with a time and offset: calendar
/// (`2009-05-19`), week (`2009-W21-2`) or ordinal (`2009-139`) dates, basic or extended format.
///
/// ```
/// use validatorjs_rs::{is_iso8601, Iso8601Options};
/// assert!(is_iso8601("2009-05-19T14:39:22-06:00", &Iso8601Options::default()));
/// assert!(is_iso8601("2009-02-29", &Iso8601Options::default()));
/// let strict = Iso8601Options { strict: true, ..Default::default() };
/// assert!(!is_iso8601("2009-02-29", &strict));
/// ```
pub fn is_iso8601(s: &str, options: &Iso8601Options) -> bool {
    let check = if options.strict_separator {
        re!(r"^([\+-]?\d{4}(?!\d{2}\b))((-?)((0[1-9]|1[0-2])(\3([12]\d|0[1-9]|3[01]))?|W([0-4]\d|5[0-3])(-?[1-7])?|(00[1-9]|0[1-9]\d|[12]\d{2}|3([0-5]\d|6[1-6])))([T]((([01]\d|2[0-3])((:?)[0-5]\d)?|24:?00)([\.,]\d+(?!:))?)?(\17[0-5]\d([\.,]\d+)?)?([zZ]|([\+-])([01]\d|2[0-3]):?([0-5]\d)?)?)?)?$").test(s)
    } else {
        re!(r"^([\+-]?\d{4}(?!\d{2}\b))((-?)((0[1-9]|1[0-2])(\3([12]\d|0[1-9]|3[01]))?|W([0-4]\d|5[0-3])(-?[1-7])?|(00[1-9]|0[1-9]\d|[12]\d{2}|3([0-5]\d|6[1-6])))([T\s]((([01]\d|2[0-3])((:?)[0-5]\d)?|24:?00)([\.,]\d+(?!:))?)?(\17[0-5]\d([\.,]\d+)?)?([zZ]|([\+-])([01]\d|2[0-3]):?([0-5]\d)?)?)?)?$").test(s)
    };
    if check && options.strict {
        return is_valid_date(s);
    }
    check
}
