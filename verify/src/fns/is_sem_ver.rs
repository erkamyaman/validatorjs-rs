use crate::*;

/// `isSemVer`.
pub fn is_sem_ver(str: Value) -> Result<bool, String> {
    let s = assert_string(&str)?;
    Ok(validatorjs_rs::is_sem_ver(&s))
}
