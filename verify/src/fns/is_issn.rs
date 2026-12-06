use crate::*;

/// `isISSN`.
pub fn is_issn(str: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    if present(&options).is_some_and(Value::is_null) {
        return Err(type_error(
            "Cannot read properties of null (reading 'require_hyphen')",
        ));
    }
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::IssnOptions {
        require_hyphen: o.flag("require_hyphen", false),
        case_sensitive: o.flag("case_sensitive", false),
    };
    Ok(validatorjs_rs::is_issn(&s, &options))
}
