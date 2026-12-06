//! Port of validator.js `src/lib/isUUID.js`.

use crate::js::re;

/// Which UUIDs [`is_uuid`] accepts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UuidVersion {
    /// Version 1 (validator.js `1`).
    V1,
    /// Version 2.
    V2,
    /// Version 3.
    V3,
    /// Version 4.
    V4,
    /// Version 5.
    V5,
    /// Version 6.
    V6,
    /// Version 7.
    V7,
    /// Version 8.
    V8,
    /// The nil UUID, all zeros (validator.js `nil`).
    Nil,
    /// The max UUID, all `f` (validator.js `max`).
    Max,
    /// Any 8-4-4-4-12 hex layout, whatever its version and variant digits (validator.js `loose`).
    Loose,
    /// Versions 1 to 8 with the RFC 9562 variant, nil or max (validator.js `all`, the default).
    #[default]
    All,
}

/// Whether `s` is a UUID of the given version (any case).
///
/// ```
/// use validatorjs_rs::{is_uuid, UuidVersion};
/// assert!(is_uuid("A987FBC9-4BED-3078-8F07-9141BA07C9F3", UuidVersion::V3));
/// assert!(is_uuid("713ae7e3-cb32-45f9-adcb-7c4fa86b90c1", UuidVersion::All));
/// assert!(!is_uuid("713ae7e3-cb32-45f9-adcb-7c4fa86b90c1", UuidVersion::V1));
/// ```
pub fn is_uuid(s: &str, version: UuidVersion) -> bool {
    let re = match version {
        UuidVersion::V1 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-1[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V2 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-2[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V3 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-3[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V4 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-4[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V5 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-5[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V6 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-6[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V7 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-7[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::V8 => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-8[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::Nil => re!(r"^00000000-0000-0000-0000-000000000000$", "i"),
        UuidVersion::Max => re!(r"^ffffffff-ffff-ffff-ffff-ffffffffffff$", "i"),
        UuidVersion::Loose => {
            re!(
                r"^[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}$",
                "i"
            )
        }
        UuidVersion::All => re!(
            r"^(?:[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$",
            "i"
        ),
    };
    re.test(s)
}
