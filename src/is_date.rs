//! Port of validator.js `src/lib/isDate.js`.

use crate::js::re;

/// Options for [`is_date`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateOptions {
    /// The date format: a year (`YYYY` or `YY`), a month (`M` or `MM`) and a day (`D` or `DD`)
    /// in year-month-day, month-day-year or day-month-year order, separated by `/`, `.` or `-`.
    /// Case does not matter. Default `"YYYY/MM/DD"`.
    pub format: String,
    /// The separators a date may use; the format's separator is the first of these it
    /// contains. Default `["/", "-"]`.
    pub delimiters: Vec<String>,
    /// Require the date to be exactly as long as the format and to use the format's separator.
    /// Default `false`.
    pub strict_mode: bool,
}

impl Default for DateOptions {
    fn default() -> Self {
        DateOptions {
            format: "YYYY/MM/DD".into(),
            delimiters: vec!["/".into(), "-".into()],
            strict_mode: false,
        }
    }
}

/// The current year in UTC.
pub(crate) fn current_year() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn find<T: Eq>(haystack: &[T], needle: &[T]) -> bool {
    match needle {
        [] => true,
        [u] => haystack.contains(u),
        _ => haystack.windows(needle.len()).any(|w| w == needle),
    }
}

/// `s.split(sep)`, `[s]` when `sep` is `undefined`, one unit per item when it is empty.
fn split<'a, T: Eq>(s: &'a [T], sep: Option<&[T]>) -> Vec<&'a [T]> {
    match sep {
        None => vec![s],
        Some([]) => s.chunks(1).collect(),
        Some([u]) => s.split(|c| c == u).collect(),
        Some(sep) => {
            let mut out = Vec::new();
            let mut start = 0;
            let mut i = 0;
            while i + sep.len() <= s.len() {
                if &s[i..i + sep.len()] == sep {
                    out.push(&s[start..i]);
                    i += sep.len();
                    start = i;
                } else {
                    i += 1;
                }
            }
            out.push(&s[start..]);
            out
        }
    }
}

fn number<T: Copy + Into<u32>>(units: &[T]) -> Option<i64> {
    units.iter().try_fold(0, |acc, &u| {
        let u: u32 = u.into();
        (0x30..=0x39)
            .contains(&u)
            .then(|| acc * 10 + i64::from(u - 0x30))
    })
}

/// Whether `format` is a format [`is_date`] understands.
fn is_valid_format(format: &str) -> bool {
    re!(
        r"(^(y{4}|y{2})[.\/-](m{1,2})[.\/-](d{1,2})$)|(^(m{1,2})[.\/-](d{1,2})[.\/-]((y{4}|y{2})$))|(^(d{1,2})[.\/-](m{1,2})[.\/-]((y{4}|y{2})$))",
        "gi"
    )
    .test(format)
}

/// Whether `s` is a date written in `options.format`, and a real day of the calendar (no
/// February 30). A two-digit year is in this century when below the current year's last two
/// digits, else in the last one.
///
/// ```
/// use validatorjs_rs::{is_date, DateOptions};
/// assert!(is_date("2020/02/29", &DateOptions::default()));
/// assert!(!is_date("2019/02/29", &DateOptions::default()));
/// let opts = DateOptions { format: "DD.MM.YYYY".into(), delimiters: vec![".".into()], strict_mode: true };
/// assert!(is_date("15.07.2002", &opts));
/// ```
pub fn is_date(s: &str, options: &DateOptions) -> bool {
    if !is_valid_format(&options.format) {
        return false;
    }
    if s.is_ascii() && options.format.is_ascii() && options.delimiters.iter().all(|d| d.is_ascii())
    {
        let delimiters: Vec<&[u8]> = options.delimiters.iter().map(|d| d.as_bytes()).collect();
        let lower = options.format.to_lowercase();
        return date_parts(
            s.as_bytes(),
            options.format.as_bytes(),
            &delimiters,
            lower.as_bytes(),
            options.strict_mode,
        );
    }
    let input: Vec<u16> = s.encode_utf16().collect();
    let format: Vec<u16> = options.format.encode_utf16().collect();
    let delimiters: Vec<Vec<u16>> = options
        .delimiters
        .iter()
        .map(|d| d.encode_utf16().collect())
        .collect();
    let delimiters: Vec<&[u16]> = delimiters.iter().map(Vec::as_slice).collect();
    let lower: Vec<u16> = options.format.to_lowercase().encode_utf16().collect();
    date_parts(&input, &format, &delimiters, &lower, options.strict_mode)
}

fn date_parts<T: Copy + Eq + Into<u32>>(
    input: &[T],
    format: &[T],
    delimiters: &[&[T]],
    lower: &[T],
    strict_mode: bool,
) -> bool {
    if strict_mode && input.len() != format.len() {
        return false;
    }
    let format_delimiter = delimiters.iter().find(|d| find(format, d)).copied();
    let date_delimiter = if strict_mode {
        format_delimiter
    } else {
        delimiters.iter().find(|d| find(input, d)).copied()
    };
    let date_words = split(input, date_delimiter);
    let format_words = split(lower, format_delimiter);
    let (mut year, mut month, mut day) = (None, None, None);
    for i in 0..date_words.len().max(format_words.len()) {
        let (Some(&date_word), Some(&format_word)) = (date_words.get(i), format_words.get(i))
        else {
            return false;
        };
        if date_word.is_empty() || format_word.is_empty() || date_word.len() != format_word.len() {
            return false;
        }
        match Into::<u32>::into(format_word[0]) {
            0x79 => year = Some(date_word),
            0x6D => month = Some(date_word),
            0x64 => day = Some(date_word),
            _ => {}
        }
    }
    let (Some(y), Some(m), Some(d)) = (year, month, day) else {
        return false;
    };
    // `new Date("YYYY-MM-DDT00:00:00.000Z")` is valid only for ASCII digits, a month from 1 to 12
    // and a day from 1 to 31, and rolls a day past the month's end into the next month.
    let year = match (y.len(), number(y)) {
        (2, Some(yy)) => {
            yy + if yy < current_year() % 100 {
                2000
            } else {
                1900
            }
        }
        (4, Some(yyyy)) => yyyy,
        _ => return false,
    };
    let (Some(month), Some(day)) = (
        number(m).filter(|_| m.len() <= 2),
        number(d).filter(|_| d.len() <= 2),
    ) else {
        return false;
    };
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

/// `isDate(date, format)` with the default delimiters, as `isTaxID` calls it.
pub(crate) fn is_date_in(date: &str, format: &str) -> bool {
    is_date(
        date,
        &DateOptions {
            format: format.into(),
            ..Default::default()
        },
    )
}
