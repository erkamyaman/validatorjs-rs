use crate::*;

/// `normalizeEmail`: no `assertString`, so a non-string fails at `email.split`.
pub fn normalize_email(email: Value, options: Option<Value>) -> Result<Value, String> {
    let o = Opts::from_arg(&options);
    let options = validatorjs_rs::NormalizeEmailOptions {
        all_lowercase: o.flag("all_lowercase", true),
        gmail_lowercase: o.flag("gmail_lowercase", true),
        gmail_remove_dots: o.flag("gmail_remove_dots", true),
        gmail_remove_subaddress: o.flag("gmail_remove_subaddress", true),
        gmail_convert_googlemaildotcom: o.flag("gmail_convert_googlemaildotcom", true),
        outlookdotcom_lowercase: o.flag("outlookdotcom_lowercase", true),
        outlookdotcom_remove_subaddress: o.flag("outlookdotcom_remove_subaddress", true),
        yahoo_lowercase: o.flag("yahoo_lowercase", true),
        yahoo_remove_subaddress: o.flag("yahoo_remove_subaddress", true),
        yandex_lowercase: o.flag("yandex_lowercase", true),
        yandex_convert_yandexru: o.flag("yandex_convert_yandexru", true),
        icloud_lowercase: o.flag("icloud_lowercase", true),
        icloud_remove_subaddress: o.flag("icloud_remove_subaddress", true),
    };
    let s = match as_js_string(&email) {
        Some(s) => s,
        None if email.is_null() || is_undefined(&email) => {
            return Err(type_error(format!(
                "Cannot read properties of {} (reading 'split')",
                js_string(&email)
            )));
        }
        None => return Err(type_error("email.split is not a function")),
    };
    Ok(match validatorjs_rs::normalize_email(&s, &options) {
        Some(n) => Value::String(n),
        None => Value::Bool(false),
    })
}
