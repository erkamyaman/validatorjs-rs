//! The verification surface: one function per validator.js export, taking the arguments as
//! JavaScript gave them (JSON values with rust-anything's markers for `undefined`, NaN and lone
//! surrogates). Each reads its arguments the way validator.js reads them, calls the
//! `validatorjs-rs` API, and returns what validator.js returns or the error it throws as
//! `"Class: message"` (a plain `Error` as its message alone). `rust-anything diff` runs these through napi; `tests/recorded.rs` runs
//! them on the recorded cases without Node.

#![forbid(unsafe_code)]

pub mod dispatch;
pub mod fns;
pub mod js;

pub use serde_json::{Map, Value};

/// Whether a value is rust-anything's `undefined` marker.
pub fn is_undefined(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

/// An optional argument, `None` when it was left out or `undefined`.
pub fn present(v: &Option<Value>) -> Option<&Value> {
    v.as_ref().filter(|v| !is_undefined(v))
}

/// The string inside a value: a plain string, or a marked one with lone surrogates (those become
/// U+FFFD, since a Rust `&str` cannot hold them).
pub fn as_js_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) if o.len() == 1 => {
            let units: Vec<u16> = o
                .get("$utf16")?
                .as_array()?
                .iter()
                .map(|u| u.as_u64().and_then(|u| u16::try_from(u).ok()))
                .collect::<Option<_>>()?;
            Some(String::from_utf16_lossy(&units))
        }
        _ => None,
    }
}

/// Whether a string value held lone surrogates.
pub fn has_lone_surrogates(v: &Value) -> bool {
    v.as_object().is_some_and(|o| o.contains_key("$utf16"))
}

/// A JS number inside a value, plain or marked (`{"$num": "NaN"}`).
pub fn as_js_number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => match o.get("$num")?.as_str()? {
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            "-0" => Some(-0.0),
            _ => None,
        },
        _ => None,
    }
}

/// `typeof v`.
pub fn type_of(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(o) if o.len() == 1 => match o.keys().next().map(String::as_str) {
            Some("$undefined") => "undefined",
            Some("$utf16") => "string",
            Some("$num") => "number",
            Some("$bigint") => "bigint",
            _ => "object",
        },
        Value::Object(_) => "object",
    }
}

/// `v.constructor.name` for a value that is not null or undefined.
pub fn constructor_name(v: &Value) -> String {
    match v {
        Value::Bool(_) => "Boolean".into(),
        Value::Number(_) => "Number".into(),
        Value::String(_) => "String".into(),
        Value::Array(_) => "Array".into(),
        Value::Object(o) => {
            if o.len() == 1 {
                match o.keys().next().map(String::as_str) {
                    Some("$utf16") => return "String".into(),
                    Some("$num") => return "Number".into(),
                    Some("$bigint") => return "BigInt".into(),
                    Some("$date") => return "Date".into(),
                    Some("$map") => return "Map".into(),
                    Some("$set") => return "Set".into(),
                    Some("$bytes") => return "Uint8Array".into(),
                    Some("$buffer") => return "Buffer".into(),
                    _ => {}
                }
            }
            match o.get("constructor") {
                None => "Object".into(),
                Some(c) => match c.as_object().and_then(|c| c.get("name")) {
                    Some(n) => js_string(n),
                    None => "undefined".into(),
                },
            }
        }
        Value::Null => "null".into(),
    }
}

/// validator.js's `assertString`: the string, or the `TypeError` it throws.
pub fn assert_string(v: &Value) -> Result<String, String> {
    if v.is_null() {
        return Err("TypeError: Expected a string but received a null".into());
    }
    if is_undefined(v) {
        return Err("TypeError: Expected a string but received a undefined".into());
    }
    match as_js_string(v) {
        Some(s) => Ok(s),
        None => Err(format!(
            "TypeError: Expected a string but received a {}",
            constructor_name(v)
        )),
    }
}

/// JS truthiness.
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if is_undefined(v) {
                return false;
            }
            if let Some(x) = as_js_number(v) {
                return !(x == 0.0 || x.is_nan());
            }
            if let Some(units) = o.get("$utf16").and_then(Value::as_array) {
                return !units.is_empty();
            }
            true
        }
    }
}

/// `String(v)`.
pub fn js_string(v: &Value) -> String {
    if is_undefined(v) {
        return "undefined".into();
    }
    if let Some(s) = as_js_string(v) {
        return s;
    }
    if let Some(x) = as_js_number(v) {
        return js::number_to_string(x);
    }
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if x.is_null() || is_undefined(x) {
                    String::new()
                } else {
                    js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        _ => "[object Object]".into(),
    }
}

/// `Number(v)`.
pub fn to_number(v: &Value) -> f64 {
    if let Some(x) = as_js_number(v) {
        return x;
    }
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Array(items) if items.is_empty() => 0.0,
        Value::Array(items) if items.len() == 1 => to_number(&Value::String(js_string(&items[0]))),
        _ => match as_js_string(v) {
            Some(s) => js::to_number(&s),
            None => f64::NAN,
        },
    }
}

/// An options argument as validator.js's `merge` sees it: an object (arrays count, as
/// `typeof [] === 'object'`), or nothing.
pub struct Opts<'a> {
    obj: Option<&'a Map<String, Value>>,
    is_array: bool,
}

impl<'a> Opts<'a> {
    pub fn new(v: Option<&'a Value>) -> Self {
        match v {
            Some(Value::Object(o)) if !is_marker(o) => Opts {
                obj: Some(o),
                is_array: false,
            },
            Some(Value::Array(_)) => Opts {
                obj: None,
                is_array: true,
            },
            _ => Opts {
                obj: None,
                is_array: false,
            },
        }
    }

    pub fn from_arg(v: &'a Option<Value>) -> Self {
        Opts::new(present(v))
    }

    /// Whether the argument was an object (or an array).
    pub fn is_object(&self) -> bool {
        self.obj.is_some() || self.is_array
    }

    /// `options[key]`, `None` when missing or `undefined`.
    pub fn get(&self, key: &str) -> Option<&'a Value> {
        self.obj?.get(key).filter(|v| !is_undefined(v))
    }

    /// Whether the object has `key` as an own property (`undefined` values count).
    pub fn has_own(&self, key: &str) -> bool {
        self.obj.is_some_and(|o| o.contains_key(key))
    }

    /// A boolean option after `merge`: the value's truthiness when set, else `default`.
    pub fn flag(&self, key: &str, default: bool) -> bool {
        self.get(key).map_or(default, truthy)
    }

    /// A string option after `merge` (`String(value)`), else `default`.
    pub fn string(&self, key: &str, default: &str) -> String {
        self.get(key).map_or_else(|| default.to_string(), js_string)
    }
}

fn is_marker(o: &Map<String, Value>) -> bool {
    o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
}

/// A library error as validator.js throws it: a plain `Error`, whose message crosses alone.
pub fn lib_err(e: validatorjs_rs::Error) -> String {
    e.to_string()
}

/// A JS `TypeError`.
pub fn type_error(msg: impl std::fmt::Display) -> String {
    format!("TypeError: {msg}")
}

/// A JS value for a number result (`NaN`, `Infinity` and `-0` marked).
pub fn number_value(x: f64) -> Value {
    if x.is_nan() {
        serde_json::json!({ "$num": "NaN" })
    } else if x.is_infinite() {
        serde_json::json!({ "$num": if x > 0.0 { "Infinity" } else { "-Infinity" } })
    } else if x == 0.0 && x.is_sign_negative() {
        serde_json::json!({ "$num": "-0" })
    } else if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
