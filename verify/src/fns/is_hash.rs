use super::is_uuid::object_prototype_key;
use crate::*;
use validatorjs_rs::HashAlgorithm;

/// `isHash`: validator.js builds `^[a-fA-F0-9]{${lengths[algorithm]}}$`, so an unknown
/// algorithm gives the literal pattern `{undefined}`.
pub fn is_hash(str: Value, algorithm: Option<Value>) -> Result<bool, String> {
    let s = assert_string(&str)?;
    let name = present(&algorithm).map_or_else(|| "undefined".to_string(), js_string);
    let algorithm = match name.as_str() {
        "md5" => HashAlgorithm::Md5,
        "md4" => HashAlgorithm::Md4,
        "sha1" => HashAlgorithm::Sha1,
        "sha256" => HashAlgorithm::Sha256,
        "sha384" => HashAlgorithm::Sha384,
        "sha512" => HashAlgorithm::Sha512,
        "ripemd128" => HashAlgorithm::Ripemd128,
        "ripemd160" => HashAlgorithm::Ripemd160,
        "tiger128" => HashAlgorithm::Tiger128,
        "tiger160" => HashAlgorithm::Tiger160,
        "tiger192" => HashAlgorithm::Tiger192,
        "crc32" => HashAlgorithm::Crc32,
        "crc32b" => HashAlgorithm::Crc32b,
        key if object_prototype_key(key) => return Ok(false),
        _ => {
            return Ok(s.len() == 12
                && s.as_bytes()[0].is_ascii_hexdigit()
                && &s[1..] == "{undefined}");
        }
    };
    Ok(validatorjs_rs::is_hash(&s, algorithm))
}
