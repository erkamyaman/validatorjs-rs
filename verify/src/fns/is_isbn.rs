use crate::*;

/// `isISBN`: `(isbn, { version })`, or the older `(isbn, version)`.
pub fn is_isbn(isbn: Value, options: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&isbn)?;
    // `String(options?.version || options)`: a version that is neither "10" nor "13" fails.
    let version = Opts::from_arg(&options)
        .get("version")
        .filter(|v| truthy(v))
        .or(present(&options))
        .filter(|v| truthy(v));
    let version = match version.map(js_string).as_deref() {
        None => None,
        Some("10") => Some(validatorjs_rs::IsbnVersion::Isbn10),
        Some("13") => Some(validatorjs_rs::IsbnVersion::Isbn13),
        Some(_) => return Ok(false),
    };
    Ok(validatorjs_rs::is_isbn(
        &s,
        &validatorjs_rs::IsbnOptions { version },
    ))
}
