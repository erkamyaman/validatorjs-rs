use crate::*;

/// `isStrongPassword`: a boolean, or the score (a number) when `options.returnScore` is truthy.
pub fn is_strong_password(str: Value, options: Option<Value>) -> Result<Value, String> {
    let s = assert_string(&str)?;
    let options = present(&options).filter(|v| truthy(v)).cloned();
    let o = Opts::from_arg(&options);
    let d = validatorjs_rs::StrongPasswordOptions::default();
    let points = |key: &str, default: f64| o.get(key).map_or(default, to_number);
    // `count >= min` compares numbers: a NaN minimum never passes, a fractional one rounds up.
    let mut unreachable = false;
    let mut min = |key: &str, default: usize| match o.get(key).map(to_number) {
        None => default,
        Some(m) if m.is_nan() => {
            unreachable = true;
            0
        }
        Some(m) => m.max(0.0).ceil().min(usize::MAX as f64) as usize,
    };
    let opts = validatorjs_rs::StrongPasswordOptions {
        min_length: min("minLength", d.min_length),
        min_lowercase: min("minLowercase", d.min_lowercase),
        min_uppercase: min("minUppercase", d.min_uppercase),
        min_numbers: min("minNumbers", d.min_numbers),
        min_symbols: min("minSymbols", d.min_symbols),
        points_per_unique: points("pointsPerUnique", d.points_per_unique),
        points_per_repeat: points("pointsPerRepeat", d.points_per_repeat),
        points_for_containing_lower: points(
            "pointsForContainingLower",
            d.points_for_containing_lower,
        ),
        points_for_containing_upper: points(
            "pointsForContainingUpper",
            d.points_for_containing_upper,
        ),
        points_for_containing_number: points(
            "pointsForContainingNumber",
            d.points_for_containing_number,
        ),
        points_for_containing_symbol: points(
            "pointsForContainingSymbol",
            d.points_for_containing_symbol,
        ),
    };
    if o.flag("returnScore", false) {
        return Ok(number_value(validatorjs_rs::strong_password_score(
            &s, &opts,
        )));
    }
    Ok(Value::Bool(
        !unreachable && validatorjs_rs::is_strong_password(&s, &opts),
    ))
}
