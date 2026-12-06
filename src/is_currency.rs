//! Port of validator.js `src/lib/isCurrency.js`.

use crate::js::{Re, re};

/// Options for [`is_currency`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyOptions {
    /// The currency symbol. Default `$`.
    pub symbol: String,
    /// The symbol must be present. Default `false`.
    pub require_symbol: bool,
    /// Allow a space between the symbol and the amount. Default `false`.
    pub allow_space_after_symbol: bool,
    /// The symbol comes after the amount. Default `false`.
    pub symbol_after_digits: bool,
    /// Allow negative amounts. Default `true`.
    pub allow_negatives: bool,
    /// Negative amounts are written in parentheses. Default `false`.
    pub parens_for_negatives: bool,
    /// The minus sign goes right before the digits (after the symbol). Default `false`.
    pub negative_sign_before_digits: bool,
    /// The minus sign goes after the digits. Default `false`.
    pub negative_sign_after_digits: bool,
    /// Allow a space where the minus sign of a positive amount would be (`R 123`). Default
    /// `false`.
    pub allow_negative_sign_placeholder: bool,
    /// The thousands separator. Default `,`.
    pub thousands_separator: String,
    /// The decimal separator. Default `.`.
    pub decimal_separator: String,
    /// Allow a decimal part. Default `true`.
    pub allow_decimal: bool,
    /// Require a decimal part. Default `false`.
    pub require_decimal: bool,
    /// The allowed numbers of digits after the decimal separator. Default `[2]`.
    pub digits_after_decimal: Vec<usize>,
    /// Allow a space after the digits. Default `false`.
    pub allow_space_after_digits: bool,
}

impl Default for CurrencyOptions {
    fn default() -> Self {
        CurrencyOptions {
            symbol: "$".into(),
            require_symbol: false,
            allow_space_after_symbol: false,
            symbol_after_digits: false,
            allow_negatives: true,
            parens_for_negatives: false,
            negative_sign_before_digits: false,
            negative_sign_after_digits: false,
            allow_negative_sign_placeholder: false,
            thousands_separator: ",".into(),
            decimal_separator: ".".into(),
            allow_decimal: true,
            require_decimal: false,
            digits_after_decimal: vec![2],
            allow_space_after_digits: false,
        }
    }
}

fn currency_pattern(o: &CurrencyOptions) -> String {
    let decimal_digits = match o.digits_after_decimal.split_first() {
        None => r"\d{undefined}".to_string(),
        Some((first, rest)) => rest.iter().fold(format!(r"\d{{{first}}}"), |acc, d| {
            format!(r"{acc}|\d{{{d}}}")
        }),
    };
    // Only the first non-word character of the symbol is escaped (the regex has no `g`).
    let symbol = re!(r"\W").replace_with(&o.symbol, false, |m| {
        format!("\\{}", m[0].as_deref().unwrap_or_default())
    });
    let symbol = format!("({symbol}){}", if o.require_symbol { "" } else { "?" });
    let negative = "-?";
    let whole_dollar_amount_with_sep =
        format!(r"[1-9]\d{{0,2}}(\{}\d{{3}})*", o.thousands_separator);
    let whole_dollar_amount = format!(r"(0|[1-9]\d*|{whole_dollar_amount_with_sep})?");
    let decimal_amount = format!(
        r"(\{}({decimal_digits})){}",
        o.decimal_separator,
        if o.require_decimal { "" } else { "?" }
    );
    let mut pattern = whole_dollar_amount;
    if o.allow_decimal || o.require_decimal {
        pattern += &decimal_amount;
    }
    if o.allow_negatives && !o.parens_for_negatives {
        if o.negative_sign_after_digits {
            pattern += negative;
        } else if o.negative_sign_before_digits {
            pattern = format!("{negative}{pattern}");
        }
    }
    if o.allow_negative_sign_placeholder {
        pattern = format!(r"( (?!\-))?{pattern}");
    } else if o.allow_space_after_symbol {
        pattern = format!(" ?{pattern}");
    } else if o.allow_space_after_digits {
        pattern += "( (?!$))?";
    }
    if o.symbol_after_digits {
        pattern += &symbol;
    } else {
        pattern = format!("{symbol}{pattern}");
    }
    if o.allow_negatives {
        if o.parens_for_negatives {
            pattern = format!(r"(\({pattern}\)|{pattern})");
        } else if !(o.negative_sign_before_digits || o.negative_sign_after_digits) {
            pattern = format!("{negative}{pattern}");
        }
    }
    format!(r"^(?!-? )(?=.*\d){pattern}$")
}

/// Whether `s` is an amount of money in the format the options describe (by default `$`
/// optional, `,` thousands, `.` and two decimals, a leading minus allowed).
///
/// The check is a regex built from the options as validator.js builds it, so separators and
/// symbols are spliced in nearly raw: only their first non-word character is escaped. Options
/// that make an invalid regex (JS throws) give `false`.
///
/// ```
/// use validatorjs_rs::{is_currency, CurrencyOptions};
/// let usd = CurrencyOptions::default();
/// assert!(is_currency("-$10,123.45", &usd));
/// assert!(!is_currency("$10,123.456", &usd));
/// let eur = CurrencyOptions {
///     symbol: "€".into(),
///     symbol_after_digits: true,
///     allow_space_after_digits: true,
///     thousands_separator: ".".into(),
///     decimal_separator: ",".into(),
///     ..Default::default()
/// };
/// assert!(is_currency("1.234,56 €", &eur));
/// ```
pub fn is_currency(s: &str, options: &CurrencyOptions) -> bool {
    Re::dynamic(&currency_pattern(options), "").is_some_and(|re| re.test(s))
}
