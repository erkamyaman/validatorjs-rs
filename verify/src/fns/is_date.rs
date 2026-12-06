use crate::*;

/// `isDate`: `(input, options)`, or the older `(input, format)`. A `Date` object is valid when
/// it holds a time and `strictMode` is off.
pub fn is_date(input: Value, options: Option<Value>) -> Result<bool, String> {
    let defaults = validatorjs_rs::DateOptions::default();
    let mut bad_delimiters = None;
    let options = match present(&options) {
        Some(Value::String(format)) => validatorjs_rs::DateOptions {
            format: format.clone(),
            ..defaults
        },
        _ => {
            let o = Opts::from_arg(&options);
            let delimiters = match o.get("delimiters") {
                None => defaults.delimiters,
                Some(Value::Array(items)) => items.iter().map(js_string).collect(),
                Some(v) => {
                    bad_delimiters = Some(if v.is_null() {
                        "Cannot read properties of null (reading 'find')"
                    } else {
                        "options.delimiters.find is not a function"
                    });
                    Vec::new()
                }
            };
            validatorjs_rs::DateOptions {
                format: o.get("format").map_or(defaults.format, js_string),
                delimiters,
                strict_mode: o.flag("strictMode", false),
            }
        }
    };
    if let Some(date) = input.as_object().and_then(|o| o.get("$date")) {
        return Ok(!options.strict_mode && date.is_string());
    }
    let Some(s) = as_js_string(&input) else {
        return Ok(false);
    };
    if let Some(msg) = bad_delimiters {
        let strict_mismatch = options.strict_mode && js::len16(&s) != js::len16(&options.format);
        if is_valid_format(&options.format) && !strict_mismatch {
            return Err(type_error(msg));
        }
    }
    if let Some(part) = missing_part(&s, &options) {
        return Err(type_error(format!(
            "Cannot read properties of undefined (reading '{}')",
            if part == 'y' { "startsWith" } else { "length" }
        )));
    }
    Ok(validatorjs_rs::is_date(&s, &options))
}

/// The part (`y`, `m` or `d`) validator.js reads from its parsed date while it is missing,
/// which throws: a format whose separator is not the first delimiter it contains.
fn missing_part(input: &str, o: &validatorjs_rs::DateOptions) -> Option<char> {
    let format = &o.format;
    let format_delimiter = o.delimiters.iter().find(|d| format.contains(d.as_str()));
    let date_delimiter = if o.strict_mode {
        format_delimiter
    } else {
        o.delimiters.iter().find(|d| input.contains(d.as_str()))
    };
    let lower = format.to_lowercase();
    let format_words = split(&lower, format_delimiter);
    let keys: Vec<char> = format_words
        .iter()
        .filter_map(|w| w.chars().next())
        .collect();
    if ['y', 'm', 'd'].iter().all(|k| keys.contains(k)) || !is_valid_format(format) {
        return None;
    }
    if o.strict_mode && input.encode_utf16().count() != format.encode_utf16().count() {
        return None;
    }
    let date_words = split(input, date_delimiter);
    if date_words.len() != format_words.len()
        || date_words.iter().zip(&format_words).any(|(d, f)| {
            d.is_empty() || f.is_empty() || d.encode_utf16().count() != f.encode_utf16().count()
        })
    {
        return None;
    }
    let value = |k: char| {
        keys.iter()
            .rposition(|&c| c == k)
            .map(|i| date_words[i].as_str())
    };
    let Some(y) = value('y') else {
        return Some('y');
    };
    if y.starts_with('-') {
        return None;
    }
    if y.encode_utf16().count() == 2 && js::parse_int(y, 10).is_nan() {
        return None;
    }
    if value('m').is_none() {
        return Some('m');
    }
    value('d').is_none().then_some('d')
}

fn split(s: &str, sep: Option<&String>) -> Vec<String> {
    match sep {
        None => vec![s.to_string()],
        Some(sep) if sep.is_empty() => s
            .encode_utf16()
            .map(|u| String::from_utf16_lossy(&[u]))
            .collect(),
        Some(sep) => s.split(sep.as_str()).map(str::to_string).collect(),
    }
}

/// validator.js's format check, `/(^(y{4}|y{2})[.\/-](m{1,2})[.\/-](d{1,2})$)|.../gi`.
fn is_valid_format(format: &str) -> bool {
    let lower = format.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split(['.', '/', '-']).collect();
    let run =
        |s: &str, c: char, lens: &[usize]| lens.contains(&s.len()) && s.chars().all(|x| x == c);
    let (y, md) = (&[2, 4][..], &[1, 2][..]);
    parts.len() == 3
        && (run(parts[0], 'y', y) && run(parts[1], 'm', md) && run(parts[2], 'd', md)
            || run(parts[0], 'm', md) && run(parts[1], 'd', md) && run(parts[2], 'y', y)
            || run(parts[0], 'd', md) && run(parts[1], 'm', md) && run(parts[2], 'y', y))
}
