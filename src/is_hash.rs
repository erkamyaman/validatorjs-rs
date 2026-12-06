//! Port of validator.js `src/lib/isHash.js`.

use crate::js::re;

/// The hash algorithms [`is_hash`] knows, by digest length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashAlgorithm {
    /// MD5, 32 hex digits.
    Md5,
    /// MD4, 32 hex digits.
    Md4,
    /// SHA-1, 40 hex digits.
    Sha1,
    /// SHA-256, 64 hex digits.
    Sha256,
    /// SHA-384, 96 hex digits.
    Sha384,
    /// SHA-512, 128 hex digits.
    Sha512,
    /// RIPEMD-128, 32 hex digits.
    Ripemd128,
    /// RIPEMD-160, 40 hex digits.
    Ripemd160,
    /// Tiger/128, 32 hex digits.
    Tiger128,
    /// Tiger/160, 40 hex digits.
    Tiger160,
    /// Tiger/192, 48 hex digits.
    Tiger192,
    /// CRC-32, 8 hex digits.
    Crc32,
    /// CRC-32b, 8 hex digits.
    Crc32b,
}

/// Whether `s` is a hex digest of the length `algorithm` produces (any case).
///
/// ```
/// use validatorjs_rs::{is_hash, HashAlgorithm};
/// assert!(is_hash("d94f3f016ae679c3008de268209132f2", HashAlgorithm::Md5));
/// assert!(!is_hash("d94f3f016ae679c3008de268209132f2", HashAlgorithm::Sha1));
/// ```
pub fn is_hash(s: &str, algorithm: HashAlgorithm) -> bool {
    let re = match algorithm {
        HashAlgorithm::Md5
        | HashAlgorithm::Md4
        | HashAlgorithm::Ripemd128
        | HashAlgorithm::Tiger128 => re!(r"^[a-fA-F0-9]{32}$"),
        HashAlgorithm::Sha1 | HashAlgorithm::Ripemd160 | HashAlgorithm::Tiger160 => {
            re!(r"^[a-fA-F0-9]{40}$")
        }
        HashAlgorithm::Sha256 => re!(r"^[a-fA-F0-9]{64}$"),
        HashAlgorithm::Sha384 => re!(r"^[a-fA-F0-9]{96}$"),
        HashAlgorithm::Sha512 => re!(r"^[a-fA-F0-9]{128}$"),
        HashAlgorithm::Tiger192 => re!(r"^[a-fA-F0-9]{48}$"),
        HashAlgorithm::Crc32 | HashAlgorithm::Crc32b => re!(r"^[a-fA-F0-9]{8}$"),
    };
    re.test(s)
}
