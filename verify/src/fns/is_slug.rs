use crate::*;

/// `isSlug`.
pub fn is_slug(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_slug(&s))
}
