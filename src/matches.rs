//! Port of validator.js `src/lib/matches.js`.

use crate::js::Re;

/// Why [`matches`](fn@crate::matches) could not build its regex (JS throws a `SyntaxError` for both).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidRegExp {
    /// A flag is not one of `dgimsuvy`, appears twice, or `u` and `v` are both set.
    Flags,
    /// The pattern is not a valid JS regex under those flags.
    Pattern,
}

fn valid_flags(flags: &str) -> bool {
    let mut seen = String::new();
    for c in flags.chars() {
        if !"dgimsuvy".contains(c) || seen.contains(c) {
            return false;
        }
        seen.push(c);
    }
    !(seen.contains('u') && seen.contains('v'))
}

/// Whether `s` matches the JS regex `pattern` with `flags`, as `new RegExp(pattern, flags)`
/// would. With the sticky flag `y` the match must start at the beginning of `s`.
///
/// ```
/// use validatorjs_rs::{matches, InvalidRegExp};
/// assert_eq!(matches("xyzABC", "abc", "i"), Ok(true));
/// assert_eq!(matches("xyzABC", "abc", ""), Ok(false));
/// assert_eq!(matches("xabc", "abc", "y"), Ok(false));
/// assert_eq!(matches("abc", "(", ""), Err(InvalidRegExp::Pattern));
/// assert_eq!(matches("abc", "a", "x"), Err(InvalidRegExp::Flags));
/// ```
pub fn matches(s: &str, pattern: &str, flags: &str) -> Result<bool, InvalidRegExp> {
    if !valid_flags(flags) {
        return Err(InvalidRegExp::Flags);
    }
    let re = Re::dynamic(pattern, flags).ok_or(InvalidRegExp::Pattern)?;
    let units: Vec<u16> = s.encode_utf16().collect();
    let found = re.find_at(&units, 0);
    Ok(if flags.contains('y') {
        found.is_some_and(|m| m.start == 0)
    } else {
        found.is_some()
    })
}
