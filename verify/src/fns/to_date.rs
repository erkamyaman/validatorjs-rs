use crate::*;

/// `toDate`: the time in epoch milliseconds, or `null`.
pub fn to_date(date: Value) -> Result<Option<f64>, String> {
    let s = assert_string(&date)?;
    Ok(validatorjs_rs::to_date(&s))
}
