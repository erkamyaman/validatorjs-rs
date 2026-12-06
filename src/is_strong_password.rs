//! Port of validator.js `src/lib/isStrongPassword.js`.

use std::collections::HashMap;

use crate::js::{len16, re};

/// Options for [`is_strong_password`] and [`strong_password_score`].
#[derive(Debug, Clone, PartialEq)]
pub struct StrongPasswordOptions {
    /// The shortest length allowed, in UTF-16 code units. Default `8`.
    pub min_length: usize,
    /// The fewest lowercase ASCII letters. Default `1`.
    pub min_lowercase: usize,
    /// The fewest uppercase ASCII letters. Default `1`.
    pub min_uppercase: usize,
    /// The fewest ASCII digits. Default `1`.
    pub min_numbers: usize,
    /// The fewest symbols (``-#!$@£%^&*()_+|~=`{}[]:";'<>?,./\`` and space). Default `1`.
    pub min_symbols: usize,
    /// Score points per distinct character. Default `1`.
    pub points_per_unique: f64,
    /// Score points per repeated character. Default `0.5`.
    pub points_per_repeat: f64,
    /// Score points for having a lowercase letter. Default `10`.
    pub points_for_containing_lower: f64,
    /// Score points for having an uppercase letter. Default `10`.
    pub points_for_containing_upper: f64,
    /// Score points for having a digit. Default `10`.
    pub points_for_containing_number: f64,
    /// Score points for having a symbol. Default `10`.
    pub points_for_containing_symbol: f64,
}

impl Default for StrongPasswordOptions {
    fn default() -> Self {
        StrongPasswordOptions {
            min_length: 8,
            min_lowercase: 1,
            min_uppercase: 1,
            min_numbers: 1,
            min_symbols: 1,
            points_per_unique: 1.0,
            points_per_repeat: 0.5,
            points_for_containing_lower: 10.0,
            points_for_containing_upper: 10.0,
            points_for_containing_number: 10.0,
            points_for_containing_symbol: 10.0,
        }
    }
}

struct Analysis {
    length: usize,
    unique_chars: usize,
    uppercase: usize,
    lowercase: usize,
    numbers: usize,
    symbols: usize,
}

fn analyze(password: &str) -> Analysis {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in password.chars() {
        *counts.entry(c).or_default() += 1;
    }
    let mut a = Analysis {
        length: len16(password),
        unique_chars: counts.len(),
        uppercase: 0,
        lowercase: 0,
        numbers: 0,
        symbols: 0,
    };
    for (c, n) in counts {
        let c = c.to_string();
        if re!(r"^[A-Z]$").test(&c) {
            a.uppercase += n;
        } else if re!(r"^[a-z]$").test(&c) {
            a.lowercase += n;
        } else if re!(r"^[0-9]$").test(&c) {
            a.numbers += n;
        } else if re!(r#"^[-#!$@£%^&*()_+|~=`{}\[\]:";'<>?,.\/\\ ]$"#).test(&c) {
            a.symbols += n;
        }
    }
    a
}

/// Whether `s` is long enough and has enough lowercase letters, uppercase letters, digits and
/// symbols.
///
/// ```
/// use validatorjs_rs::{is_strong_password, StrongPasswordOptions};
/// let opts = StrongPasswordOptions::default();
/// assert!(is_strong_password("Abcdef1!", &opts));
/// assert!(!is_strong_password("abcdef1!", &opts));
/// ```
pub fn is_strong_password(s: &str, options: &StrongPasswordOptions) -> bool {
    let a = analyze(s);
    a.length >= options.min_length
        && a.lowercase >= options.min_lowercase
        && a.uppercase >= options.min_uppercase
        && a.numbers >= options.min_numbers
        && a.symbols >= options.min_symbols
}

/// The strength score of `s` (validator.js's `returnScore`): points per distinct and per
/// repeated character (the length counts UTF-16 code units, the characters count code points,
/// so an emoji also scores a repeat), plus points for each kind of character present.
///
/// ```
/// use validatorjs_rs::{strong_password_score, StrongPasswordOptions};
/// let opts = StrongPasswordOptions::default();
/// assert_eq!(strong_password_score("aab", &opts), 12.5);
/// assert_eq!(strong_password_score("Ab1!", &opts), 44.0);
/// ```
pub fn strong_password_score(s: &str, options: &StrongPasswordOptions) -> f64 {
    let a = analyze(s);
    let mut points = a.unique_chars as f64 * options.points_per_unique;
    points += (a.length - a.unique_chars) as f64 * options.points_per_repeat;
    for (count, bonus) in [
        (a.lowercase, options.points_for_containing_lower),
        (a.uppercase, options.points_for_containing_upper),
        (a.numbers, options.points_for_containing_number),
        (a.symbols, options.points_for_containing_symbol),
    ] {
        if count > 0 {
            points += bonus;
        }
    }
    points
}
