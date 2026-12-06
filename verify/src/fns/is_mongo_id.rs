use crate::*;

/// `isMongoId`.
pub fn is_mongo_id(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_mongo_id(&s))
}
