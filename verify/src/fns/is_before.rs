use crate::*;

/// `isBefore`: `(date, options)`, or the older `(date, comparisonDate)`.
pub fn is_before(date: Value, options: Option<Value>) -> Result<bool, String> {
    let comparison = super::is_after::comparison_date(&options)?;
    let s = assert_string(&date)?;
    let options = validatorjs_rs::BeforeOptions {
        comparison_date: Some(comparison),
    };
    Ok(validatorjs_rs::is_before(&s, &options))
}
